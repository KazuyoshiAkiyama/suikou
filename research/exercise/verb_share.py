"""文書ごとに、対応表の和語の動詞と漢語の動詞の出現数を数える。

`research/lexshift/wago_verbs.py` の組を使う。エージェントの定義や指示の違いを、同じ題材で比べるために使う。

使い方: python3 -I research/exercise/verb_share.py <文書> [<文書> ...]
"""
import pathlib
import re
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "lexshift"))
from wago_verbs import PAIRS, body  # noqa: E402

NOT_IN_THE_TABLE = {"出す", "合わせる"}


def main(paths):
    for path in paths:
        text = body(pathlib.Path(path))
        wago = kango = 0
        for name, wago_re, _, kango_re in PAIRS:
            if name in NOT_IN_THE_TABLE:
                continue
            wago += len(re.findall(wago_re, text))
            kango += len(re.findall(kango_re, text))
        share = wago / (wago + kango) if wago + kango else 0.0
        print(f"{path}\t和語 {wago}\t漢語 {kango}\t和語の割合 {share:.0%}\t{len(text)} 字")


if __name__ == "__main__":
    main(sys.argv[1:])
