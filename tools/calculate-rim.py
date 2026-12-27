#!/usr/bin/env python3
"""Calculates the initial measurement (RIM) of the realm from its files, without starting it:

    tools/calculate-rim.py Image initramfs.cpio

It repeats what the RMM hashes while kvmtool creates the realm (RMM specification 1.0,
DEN0137). vm/realm.dtb is the device tree that kvmtool gives the realm, saved with its
--dump-dtb option. It holds the memory size and the CPUs, so save it again after changing
kvmtool or its options (docs/policy.md)."""

import argparse
import struct
from hashlib import sha256
from pathlib import Path

DTB = Path(__file__).resolve().parents[1] / "vm" / "realm.dtb"
PAGE = 0x1000
MIB = 1 << 20
# What the Pixel 6's CPUs have. The realm's boot log shows them.
BREAKPOINTS = 6
WATCHPOINTS = 4


def find_property(dtb: bytes, node: str, name: str) -> int:
    """The offset of a property's value in a device tree, in a node under the root."""
    magic, _, position, strings = struct.unpack_from(">4I", dtb)
    if magic != 0xD00DFEED:
        raise SystemExit("not a device tree")
    path = []
    while True:
        token = struct.unpack_from(">I", dtb, position)[0]
        position += 4
        if token == 1:  # a node starts, with its name
            end = dtb.index(b"\0", position)
            path.append(dtb[position:end].decode())
            position = (end + 4) & ~3
        elif token == 2:  # a node ends
            path.pop()
        elif token == 3:  # a property: its size, where its name is, and its value
            size, name_offset = struct.unpack_from(">2I", dtb, position)
            start = strings + name_offset
            if path == ["", node] and dtb[start:dtb.index(b"\0", start)].decode() == name:
                return position + 8
            position += (8 + size + 3) & ~3
        elif token != 4:
            raise SystemExit(f"the device tree has no {node}/{name}")


class Rim:
    """The measurement, extended by every step in the order of the RMM's calls."""

    def __init__(self, address_bits: int):
        # RMI_REALM_CREATE. The zeros are the flags, SVE, the PMU and the hash algorithm, SHA-256.
        settings = struct.pack("<7Q", 0, address_bits, 0, BREAKPOINTS - 1, WATCHPOINTS - 1, 0, 0)
        self.value = sha256(settings.ljust(PAGE, b"\0")).digest()

    def extend(self, kind: int, content: bytes):
        step = struct.pack("<QQ", kind, 0x100) + self.value.ljust(64, b"\0") + content
        self.value = sha256(step.ljust(0x100, b"\0")).digest()

    def add_ram(self, start: int, size: int):
        """RMI_RTT_INIT_RIPAS, which KVM calls for blocks of 2 MiB."""
        for block in range(start, start + size, 2 * MIB):
            self.extend(2, struct.pack("<QQ", block, block + 2 * MIB))

    def add_file(self, address: int, data: bytes):
        """RMI_DATA_CREATE for every page of a file."""
        start = address & -PAGE
        data = bytes(address - start) + data
        for offset in range(0, len(data), PAGE):
            page = data[offset:offset + PAGE].ljust(PAGE, b"\0")
            self.extend(0, struct.pack("<QQ", start + offset, 1) + sha256(page).digest().ljust(64, b"\0"))

    def add_cpu(self, entry: int, dtb: int):
        """RMI_REC_CREATE for the first CPU. The others start later, and are not measured."""
        cpu = bytearray(PAGE)
        struct.pack_into("<Q", cpu, 0, 1)  # it can run
        struct.pack_into("<Q", cpu, 0x200, entry)
        struct.pack_into("<Q", cpu, 0x300, dtb)  # register x0
        self.extend(1, sha256(cpu).digest().ljust(64, b"\0"))


def calculate_rim(kernel: bytes, initramfs: bytes, dtb: bytes) -> bytes:
    ram, ram_size = struct.unpack_from(">2Q", dtb, find_property(dtb, "memory", "reg"))
    # Where kvmtool puts the files.
    kernel_at = ram + struct.unpack_from("<Q", kernel, 8)[0]
    dtb_at = ram + min(ram_size, 256 * MIB) - 2 * MIB
    initramfs_at = (dtb_at - len(initramfs) - 1) & -4

    # The device tree tells the kernel where the initramfs is.
    dtb = bytearray(dtb)
    for name, address in (("linux,initrd-start", initramfs_at),
                          ("linux,initrd-end", initramfs_at + len(initramfs))):
        struct.pack_into(">Q", dtb, find_property(dtb, "chosen", name), address)

    # A realm's address space has one bit more than its RAM needs.
    rim = Rim(max(32, (ram + ram_size - 1).bit_length()) + 1)
    rim.add_ram(ram, ram_size)
    rim.add_file(kernel_at, kernel)
    rim.add_file(initramfs_at, initramfs)
    rim.add_file(dtb_at, dtb)
    rim.add_cpu(kernel_at, dtb_at)
    return rim.value


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("kernel", type=Path)
    parser.add_argument("initramfs", type=Path)
    parser.add_argument("--dtb", type=Path, default=DTB, help="default vm/realm.dtb")
    args = parser.parse_args()
    print(calculate_rim(args.kernel.read_bytes(), args.initramfs.read_bytes(), args.dtb.read_bytes()).hex())


if __name__ == "__main__":
    main()
