"""Pages of boxes with rules picked by chance, for the layout beside a browser. Writes `random.html`:

    python3 random_pages.py

`measure.cjs` then measures them in Chromium into `random.txt`. A page is always the same for its number, so
those the test knows to stand apart (`parts::flex::browser`) keep their names. The first half has the rules any
page has (`usual`), the second also rare ones (`rare`): a shape, places outside the line, shares below one,
margins below nothing.
"""

import pathlib
import random

PAGES = 200
WORDS = (
    "Rain falls hours in the field a leaf of clover gathered incomprehensibilities one cup with milk "
    "apples and cherry under that long winter road"
).split()

SHARES = ["1", "2", "1 1 100px", "0 0 80px", "2 1 50%", "0 1 auto", "1 1 auto"]
WIDTHS = ["40px", "80px", "120px", "200px", "320px", "25%", "50%", "75%", "100%", "calc(50% - 20px)"]
WIDTHS += ["min-content", "max-content", "fit-content"]
COLUMNS = [
    "1fr 1fr",
    "100px 1fr",
    "1fr 2fr 1fr",
    "auto auto",
    "auto 1fr",
    "repeat(auto-fit, minmax(120px, 1fr))",
    "repeat(auto-fill, minmax(90px, 1fr))",
    "repeat(auto-fill, 100px)",
    "minmax(60px, 200px) 1fr",
    "min-content 1fr",
    "max-content auto",
    "fit-content(120px) 1fr",
    "25% 1fr",
    "repeat(3, minmax(0, 1fr))",
    "minmax(min-content, 1fr) minmax(0, 2fr)",
    "0.3fr 0.4fr",
]
ROWS = ["40px 1fr", "auto auto", "1fr 2fr", "60px", "minmax(30px, auto) 50px"]


class Page:
    def __init__(self, number, rare):
        self.r = random.Random(number)
        self.rare = rare
        self.left = self.r.choice([3, 5, 8, 12])

    def some(self, share):
        return self.r.random() < share

    def one(self, usual, rare=()):
        return self.r.choice(list(usual) + (list(rare) if self.rare else []))

    def words(self, count):
        return " ".join(self.r.choice(WORDS) for _ in range(count))

    def in_flex(self, css):
        if self.some(0.45):
            css["flex"] = self.one(SHARES, ["1 0 0px", "0.3 1 40px"])
        else:
            if self.some(0.2):
                css["flex-grow"] = self.one(["1", "2", "0.4"])
            if self.some(0.2):
                css["flex-shrink"] = self.one(["0", "2", "3"])
            if self.some(0.15):
                usual = ["100px", "30%", "200px", "auto"]
                css["flex-basis"] = self.one(usual, ["0px", "max-content", "min-content"])
        if self.some(0.12):
            css["align-self"] = self.one(["flex-start", "flex-end", "center", "stretch", "start", "end"])
        if self.some(0.08):
            css["order"] = self.one(["-1", "1", "2"])

    def in_grid(self, css):
        if self.some(0.2):
            css["grid-column"] = self.one(["span 2", "1 / -1", "2"], ["1 / span 2", "-2", "span 3"])
        if self.some(0.1):
            css["grid-row"] = self.one(["span 2", "1", "2", "1 / span 2"])
        for name in ("align-self", "justify-self"):
            if self.some(0.15):
                css[name] = self.one(["start", "end", "center", "stretch"])

    def size(self, css):
        if self.some(0.25):
            css["width"] = self.one(WIDTHS)
        if self.some(0.12):
            css["height"] = self.one(["10px", "24px", "40px", "64px", "120px"])
        if self.some(0.12):
            css["min-width"] = self.one(["0px", "0px", "60px", "150px", "30%", "min-content"])
        if self.some(0.12):
            css["max-width"] = self.one(["90px", "180px", "50%", "300px"], ["max-content"])
        if self.some(0.06):
            css["min-height"] = self.one(["0px", "20px", "50px"])
        if self.some(0.05):
            css["max-height"] = self.one(["15px", "30px", "60px"])
        if self.some(0.06):
            css["overflow"] = "hidden"
        if self.rare and self.some(0.05):
            css["aspect-ratio"] = self.one(["2", "1", "4 / 3", "1 / 2"])

    def room(self, css, deep):
        if self.some(0.2):
            usual = ["4px", "0 8px", "8px 0", "10px 4px 2px 6px", "0 auto"]
            css["margin"] = self.one(usual, ["5%", "-4px", "0 0 0 -8px"])
        elif self.some(0.12):
            side = self.one(["left", "right", "top", "bottom"])
            css[f"margin-{side}"] = self.one(["auto", "6px", "12px"], ["10%"])
        if self.some(0.25):
            css["padding"] = self.one(["4px", "2px 10px", "8px 12px", "1px 3px 5px 7px"])
        if self.some(0.12):
            css["border"] = self.one(["1px solid", "3px solid"])
        if self.rare and deep and self.some(0.05):
            css["position"] = self.one(["relative", "absolute"])
            for side in self.r.sample(["top", "left", "right", "bottom"], self.one([1, 2, 2, 3])):
                css[side] = self.one(["0px", "5px", "10%", "20px"])

    def flex(self, css):
        if self.some(0.5):
            css["flex-direction"] = self.one(["column", "column", "column", "row-reverse", "column-reverse"])
        if self.some(0.4):
            css["flex-wrap"] = self.one(["wrap", "wrap", "wrap", "wrap-reverse"])
        if self.some(0.4):
            words = ["center", "flex-start", "flex-end", "stretch", "start"]
            if "column" not in css.get("flex-direction", ""):
                words.append("baseline")
            css["align-items"] = self.one(words)
        if self.some(0.4):
            words = ["center", "flex-end", "space-between", "space-around", "space-evenly", "start", "end"]
            css["justify-content"] = self.one(words)
        if self.some(0.25):
            words = ["center", "flex-start", "flex-end", "space-between", "space-around", "stretch"]
            css["align-content"] = self.one(words)

    def grid(self, css):
        css["grid-template-columns"] = self.one(COLUMNS)
        if self.some(0.25):
            css["grid-template-rows"] = self.one(ROWS)
        if self.some(0.15):
            css["grid-auto-rows"] = self.one(["30px", "minmax(20px, auto)", "1fr"])
        if self.some(0.15):
            css["grid-auto-flow"] = "row dense"
        if self.some(0.2):
            css["place-items"] = self.one(["center", "start", "end", "stretch"])
        if self.some(0.25):
            words = ["center", "end", "space-between", "space-around", "start", "stretch"]
            css["justify-content"] = self.one(words)
        if self.some(0.2):
            css["align-content"] = self.one(["center", "end", "space-between", "start", "stretch"])

    def outermost(self, css):
        if self.some(0.3):
            css["height"] = self.one(["100px", "240px", "400px"])
        if self.some(0.25):
            css["padding"] = self.one(["8px", "4px 16px"])
        if self.some(0.15):
            css["border"] = "1px solid"
        if self.some(0.1):
            css["width"] = self.one(["80%", "400px"])
        if self.some(0.1):
            css["max-width"] = "600px"
        if self.some(0.1):
            css["margin"] = self.one(["10px auto", "6px"])

    def leaf(self, css):
        self.left -= 1
        words = self.words(self.one([1, 1, 1, 2, 3, 6, 12])) if self.some(0.75) else ""
        # A box with nothing in it and no size is no part of a real page.
        if not words and not css.keys() & {"height", "min-height", "aspect-ratio"}:
            css["height"] = self.one(["8px", "20px", "50px"])
        if words and self.some(0.1):
            large = self.some(0.5)
            css["font-size"], css["line-height"] = ("20px", "28px") if large else ("11px", "14px")
        return words

    def box(self, around=None, deep=0):
        """One box with all that is in it."""
        inner = deep < 3 and self.left > 2 and self.some(0.45 if deep == 1 else 0.3)
        css = {}
        kind = None
        if deep == 0 or inner:
            kind = self.r.choices(["flex", "grid", "block"], [5, 3, 1.5] if deep == 0 else [5, 2.5, 2.5])[0]
        if kind in ("flex", "grid"):
            css["display"] = kind
            getattr(self, kind)(css)
            if self.some(0.55):
                css["gap"] = self.one(["4px", "8px", "16px", "6px 12px"], ["2%"])
        if deep == 0:
            self.outermost(css)
        else:
            if around in ("flex", "grid"):
                getattr(self, f"in_{around}")(css)
            self.size(css)
            self.room(css, deep > 1)
        if kind is None:
            inside = self.leaf(css)
        else:
            count = self.one([1, 2, 3, 3, 4, 5]) if deep else self.one([2, 3, 4, 5])
            inside = "".join(self.box(kind, deep + 1) for _ in range(count) if self.left > 0) or "<div>a</div>"
        style = "; ".join(f"{name}:{value}" for name, value in css.items())
        return f'<div style="{style}">{inside}</div>' if style else f"<div>{inside}</div>"


def pages(count):
    for rare in (False, True):
        for number in range(count):
            name = f"{'rare' if rare else 'usual'}-{number}"
            yield f'<page name="{name}"><div style="position:relative">{Page(number, rare).box()}</div></page>'


if __name__ == "__main__":
    path = pathlib.Path(__file__).with_name("random.html")
    text = "\n".join(["<!-- Written by `random_pages.py`. -->", *pages(PAGES)])
    path.write_text(text + "\n", encoding="utf-8", newline="\n")
