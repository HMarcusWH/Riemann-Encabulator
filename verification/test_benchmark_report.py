"""The measurement parser rejects incomplete and contradictory results."""
import unittest

from benchmark_reference import expected
from run_benchmarks import parse_rows


class BenchmarkReportTests(unittest.TestCase):
    def setUp(self):
        self.expected = expected()
        self.lines = [f"BENCHMARK\t{case}\t{dims}\t0\t1\t{int(case != 'rational_reject')}\t{int(case == 'rational_reject')}\t1\t2\t0\t{result}"
                      for case, (dims, result) in self.expected.items()]

    def parse(self, lines):
        return parse_rows("\n".join(lines), self.expected, 1, 1)

    def test_complete(self):
        self.assertEqual(len(self.parse(self.lines)), 10)

    def test_invalid(self):
        for lines in (self.lines[:-1], self.lines + self.lines[:1],
                      [self.lines[0].replace("5/6", "1/2"), *self.lines[1:]],
                      [self.lines[0].replace("\t1\t1\t0\t", "\t1\t0\t0\t"), *self.lines[1:]],
                      [self.lines[0].replace("\t1\t2\t0\t", "\t1\t-2\t0\t"), *self.lines[1:]]):
            with self.subTest(lines=lines), self.assertRaises(ValueError):
                self.parse(lines)


if __name__ == "__main__":
    unittest.main()
