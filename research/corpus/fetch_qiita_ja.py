"""Qiita の記事から、日本語で書き下ろされた技術文書を集める。

Qiita の検索 API は、最終更新日とストック数で記事を絞り込める。最終更新日が基準日
2022-11-30 より前の記事は、本文が LLM の普及より前に確定している。ストック数は、
読者が後から読み返す価値を認めた数であり、編集者のいない媒体で品質を選別する手掛かりになる。

作成日ではなく最終更新日で絞る。API が返すのは現在の本文であり、
基準日より後に更新された記事は、後から書き足した文を含むためである。

翻訳を除外するため、タイトルに翻訳を示す語がある記事は対象にしない。
1人の著者から取る記事は PER_AUTHOR 件までとする。上限が無いと、多作の著者の書き方が
全体を支配する。文書の条件は fetch_native_ja.py と同じにする。

認証なしの API は1時間に60回まで呼べる。1回で100件を取得するため、
STOCKS_MIN を超える記事の全件（2026-12 の時点で約2,500件）を1時間以内に取得できる。

出力は `<出力先>/<記事の ID>.md` の名前で書く。provenance.tsv に、記事の ID、URL、
作成日、最終更新日、ストック数を記録する。取得した文書は再配布しない。

ストック数の上限を指定すると、人気の低い記事を比較のために取得する。検索の結果は新しい順に
並ぶため、上限を指定した場合は作成年（2015 年から 2022 年）ごとに YEAR_PAGES ページずつ取得して、
作成の時期が偏らないようにする。

使い方:
  python3 -I fetch_qiita_ja.py <出力先>
  python3 -I fetch_qiita_ja.py <出力先> <ストック数の下限> <ストック数の上限>
"""

import json
import pathlib
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

CUTOFF = "2022-11-30"
STOCKS_MIN = 500
PER_AUTHOR = 5
PAGES = 100
YEAR_PAGES = 3
YEARS = range(2015, 2023)
DOC_MIN = 400
PROSE_MIN = 200
KANA_MIN = 300
HAN_KANA_RATIO = 10
TRANSLATED = re.compile(r"翻訳|和訳|日本語訳|邦訳|訳して|translat", re.I)
KANA = re.compile(r"[぀-ヿ]")
HAN = re.compile(r"[一-鿿]")


def acceptable(src):
    kana = len(KANA.findall(src))
    han = len(HAN.findall(src))
    prose = len(re.sub(r"\s", "", re.sub(r"```.*?```", "", src, flags=re.S)))
    return len(src) >= DOC_MIN and prose >= PROSE_MIN and kana >= KANA_MIN and han <= kana * HAN_KANA_RATIO


def page_of(number, condition):
    query = urllib.parse.urlencode({
        "query": f"updated:<{CUTOFF} {condition}", "per_page": 100, "page": number})
    req = urllib.request.Request(f"https://qiita.com/api/v2/items?{query}",
                                 headers={"User-Agent": "corpus-research"})
    for _ in range(3):
        try:
            with urllib.request.urlopen(req, timeout=60) as res:
                return json.loads(res.read().decode("utf-8"))
        except urllib.error.HTTPError as err:
            if err.code in (403, 429):
                print("API の呼び出し回数の上限に達した", file=sys.stderr)
                return None
            if err.code == 400:
                return []
            time.sleep(5)
        except (urllib.error.URLError, TimeoutError):
            time.sleep(5)
    return None


def main(argv):
    out_dir = pathlib.Path(argv[0])
    out_dir.mkdir(parents=True, exist_ok=True)
    per_author = {}
    rows = []
    seen = 0
    if len(argv) >= 3:
        low, high = int(argv[1]), int(argv[2])
        floor = f"stocks:>{low} " if low >= 0 else ""
        plan = [(number, f"{floor}stocks:<{high} created:>={year}-01-01 created:<{year + 1}-01-01")
                for year in YEARS for number in range(1, YEAR_PAGES + 1)]
    else:
        low, high = STOCKS_MIN, None
        plan = [(number, f"stocks:>{low}") for number in range(1, PAGES + 1)]
    empty = set()
    for number, condition in plan:
        if condition in empty:
            continue
        items = page_of(number, condition)
        if items is None:
            break
        if not items:
            if high is None:
                break
            empty.add(condition)
            continue
        for item in items:
            seen += 1
            # 検索の条件を、返ってきた値でもう一度確かめる。
            if item["updated_at"][:10] >= CUTOFF or item["stocks_count"] <= low:
                continue
            if high is not None and item["stocks_count"] >= high:
                continue
            if TRANSLATED.search(item["title"]) or not acceptable(item["body"]):
                continue
            author = (item.get("user") or {}).get("id", "")
            if per_author.get(author, 0) >= PER_AUTHOR:
                continue
            per_author[author] = per_author.get(author, 0) + 1
            # タイトルはフロントマターへ置く。Qiita の本文はタイトルを含まず、第1階層の
            # 見出しから始まることが多い。タイトルを見出しとして足すと、本文の無い節ができる。
            (out_dir / f"{item['id']}.md").write_text(
                f"---\ntitle: {json.dumps(item['title'], ensure_ascii=False)}\n---\n\n{item['body']}",
                encoding="utf-8")
            rows.append((item["id"], item["url"], item["created_at"], item["updated_at"],
                         str(item["stocks_count"])))
        print(f"{condition} の {number} ページ目まで: 確認 {seen} 件、採用 {len(rows)} 件",
              file=sys.stderr, flush=True)
        time.sleep(2)
    with (out_dir / "provenance.tsv").open("w", encoding="utf-8") as f:
        f.write("id\turl\tcreated\tupdated\tstocks\n")
        for row in rows:
            f.write("\t".join(row) + "\n")
    print(f"確認した記事 {seen} 件、採用した文書 {len(rows)} 件、著者 {len(per_author)} 人")


if __name__ == "__main__":
    main(sys.argv[1:])
