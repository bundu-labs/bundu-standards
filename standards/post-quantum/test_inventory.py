"""The summary table in INVENTORY.md must match its rows."""
import collections
import re
import unittest
from pathlib import Path

TEXT = (Path(__file__).parent / "INVENTORY.md").read_text()


class Inventory(unittest.TestCase):
    def test_summary_counts_match_rows(self):
        rows = collections.Counter(
            m.group(1)
            for line in TEXT.splitlines()
            if (m := re.match(r"\| \d+ +\|.*\| ([ABCDE]) +\|[^|]*\|$", line))
        )
        summary = {
            m.group(1): int(m.group(2))
            for line in TEXT.splitlines()
            if (m := re.match(r"\| ([ABCDE]) +\| (\d+) +\|", line))
        }
        self.assertEqual(dict(rows), summary)


if __name__ == "__main__":
    unittest.main()
