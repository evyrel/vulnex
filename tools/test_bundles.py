import tempfile
import unittest
from pathlib import Path

from bundles import collect, digest


class CandidateChecks(unittest.TestCase):
    def test_missing_empty_or_ambiguous(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            dmg = root / "dmg"
            dmg.mkdir()
            file = dmg / "test_0.1.0_arm64.dmg"
            file.touch()
            with self.assertRaises(ValueError):
                collect(root, "macos-arm64", "0.1.0")
            file.write_bytes(b"abc")
            self.assertEqual(digest(file), "ba7816bf8f01cfea414140de5dae2223"
                                           "b00361a396177a9cb410ff61f20015ad")
            self.assertEqual(collect(root, "macos-arm64", "0.1.0"), [file])
            with self.assertRaises(ValueError):
                collect(root, "macos-arm64", "0.1.1")
            with self.assertRaises(ValueError):
                collect(root, "windows-x64", "0.1.0")
            (dmg / "second_0.1.0_arm64.dmg").write_bytes(b"duplicate")
            with self.assertRaises(ValueError):
                collect(root, "macos-arm64", "0.1.0")


if __name__ == "__main__":
    unittest.main()
