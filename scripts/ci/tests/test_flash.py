import os
import struct
import subprocess
import tempfile
import unittest
from pathlib import Path


FLASH = Path(__file__).resolve().parents[2] / "flash"


def uf2_block(address, index=0, count=1):
    block = bytearray(512)
    struct.pack_into("<8I", block, 0, 0x0A324655, 0x9E5D5157, 0x2000, address, 256, index, count, 0xADA52840)
    struct.pack_into("<I", block, 508, 0x0AB16F30)
    return block


class PaintbrushFlashTest(unittest.TestCase):
    def test_refuses_oversized_image_before_writing(self):
        with tempfile.TemporaryDirectory() as tmp:
            directory = Path(tmp)
            volume = directory / "NICENANO"
            volume.mkdir()
            image = directory / "paintbrush-left.uf2"
            image.write_bytes(uf2_block(0x26000, 0, 2) + uf2_block(0xAD000, 1, 2))
            (volume / "INFO_UF2.TXT").write_text("Board-ID: nRF52840-nicenano-v2\nSoftDevice: S140 version 6.1.1\n")
            (volume / "CURRENT.UF2").write_bytes(uf2_block(0xACF00, 2751, 2752))
            result = subprocess.run([FLASH, image, volume], capture_output=True, text=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("0xad000", result.stderr)
            self.assertFalse((volume / image.name).exists())


class ToucanFlashTest(unittest.TestCase):
    def test_left_requires_keyboard_on_bootloader_port(self):
        with tempfile.TemporaryDirectory() as tmp:
            directory = Path(tmp)
            volume = directory / "XIAO-BOOT"
            volume.mkdir()
            image = directory / "toucan-left.uf2"
            image.write_bytes(uf2_block(0x27000))
            info = volume / "INFO_UF2.TXT"
            for name, command in {
                "uname": "echo Darwin",
                "ioreg": "echo '+-o XIAO nRF52840 Plus@00100000  <class IOUSBHostDevice>'",
                "hidutil": 'echo "0xc0de 0xcafd $PORT 1 6"',
                "cat": '/bin/cat "$@" && rm "$INFO"',
                "sleep": "exit 0",
            }.items():
                tool = directory / name
                tool.write_text("#!/bin/sh\n" + command + "\n")
                tool.chmod(0o755)
            for port, success in [("0x100000", True), ("0x200000", False)]:
                info.write_text("Board-ID: nRF52840-SeeedXiao-v1\n")
                env = dict(os.environ, PATH=tmp + os.pathsep + os.environ["PATH"], PORT=port, INFO=str(info))
                result = subprocess.run([FLASH, image, volume], env=env, capture_output=True, text=True)
                self.assertEqual(result.returncode == 0, success, result.stdout + result.stderr)
                self.assertEqual("Confirmed:" in result.stdout, success)
