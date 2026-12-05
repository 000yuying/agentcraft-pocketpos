"""POS-S002：以標準 SQLite 驗證離線重送規則，尚未採用 Rust 框架。"""
import sqlite3
import unittest

class OfflineTests(unittest.TestCase):
    def test_duplicate_sale_is_not_recorded_twice(self):
        with sqlite3.connect(":memory:") as db:
            db.execute("create table sale(id text primary key, total integer check(total >= 0))")
            db.execute("insert into sale values (?, ?)", ("sale-1", 120))
            db.commit()
            with self.assertRaises(sqlite3.IntegrityError):
                with db:
                    db.execute("insert into sale values (?, ?)", ("sale-1", 120))
            self.assertEqual(db.execute("select count(*) from sale").fetchone()[0], 1)

    def test_failed_transaction_is_rolled_back(self):
        with sqlite3.connect(":memory:") as db:
            db.execute("create table sale(total integer check(total >= 0))")
            with self.assertRaises(sqlite3.IntegrityError):
                with db:
                    db.execute("insert into sale values (120)")
                    db.execute("insert into sale values (-1)")
            self.assertEqual(db.execute("select count(*) from sale").fetchone()[0], 0)

if __name__ == "__main__":
    unittest.main()
