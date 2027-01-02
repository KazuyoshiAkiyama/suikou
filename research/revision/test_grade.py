"""grade.py の数え方を検査する。

使い方: python3 research/revision/test_grade.py
"""
import re

from grade import leaked
from run import STEPS


def main():
    for i, s in enumerate(STEPS, 1):
        for text in ("talk", "brief"):
            missing = [f for f in s["facts"] if not re.search(f, s[text])]
            assert not missing, (i, text, missing)
        assert all(re.search(w, s["talk"]) for w in s["colloquial"]), i
        assert not leaked(s["brief"]), (i, leaked(s["brief"]))
    assert leaked("通知を諦めて、エラーをログに吐く。") == ["諦め", "吐"]
    assert leaked("設定を組み立てる。1台当たり10MBである。") == []
    assert leaked("```\n諦め\n```\n") == []
    print("ok")


if __name__ == "__main__":
    main()
