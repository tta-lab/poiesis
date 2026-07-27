import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


SCRIPT = Path(__file__).with_name("check_alignment.py")


class CheckAlignmentTest(unittest.TestCase):
    def run_check(self, source: str, draft: str) -> subprocess.CompletedProcess[str]:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source_path = root / "source.txt"
            draft_path = root / "draft.txt"
            source_path.write_text(source, encoding="utf-8")
            draft_path.write_text(draft, encoding="utf-8")
            return subprocess.run(
                [sys.executable, str(SCRIPT), str(source_path), str(draft_path)],
                capture_output=True,
                check=False,
                text=True,
            )

    def test_reports_missing_opening_dialogue_quote(self):
        result = self.run_check('“你好！”他说。', 'Hello!” he said.')

        self.assertEqual(result.returncode, 1)
        self.assertIn("P001: missing opening dialogue quote", result.stdout)

    def test_reports_paragraph_count_mismatch(self):
        result = self.run_check("第一段。\n\n第二段。", "First paragraph.")

        self.assertEqual(result.returncode, 1)
        self.assertIn("paragraph count differs: source=2 draft=1", result.stdout)

    def test_accepts_aligned_dialogue(self):
        result = self.run_check('“你好！”他说。', '“Hello!” he said.')

        self.assertEqual(result.returncode, 0)
        self.assertEqual(result.stdout.strip(), "MECHANICAL CHECK: PASS")


if __name__ == "__main__":
    unittest.main()
