"""A small RON reader for the game's data files (enough for `player_anim.ron` and `weapon_models.ron`), so the
review renders read the same numbers as the game. Structs become dicts, tuples and lists become lists, maps dicts,
unit enum variants strings, `Some(x)` x and `None` None. Not a full RON implementation.
"""
import re

_TOKEN = re.compile(
    r'\s+|//[^\n]*|/\*.*?\*/|"(?:[^"\\]|\\.)*"|-?(?:\d+\.?\d*|\.\d+)(?:[eE][-+]?\d+)?|[A-Za-z_][A-Za-z0-9_]*|[(){}\[\]:,]',
    re.S,
)


def _tokens(text):
    pos, out = 0, []
    while pos < len(text):
        m = _TOKEN.match(text, pos)
        if not m:
            raise ValueError(f"ron_lite: cannot read at {pos}: {text[pos:pos + 30]!r}")
        t = m.group(0)
        pos = m.end()
        if t.isspace() or t.startswith("//") or t.startswith("/*"):
            continue
        out.append(t)
    return out


class _Reader:
    def __init__(self, toks):
        self.t, self.i = toks, 0

    def peek(self, k=0):
        return self.t[self.i + k] if self.i + k < len(self.t) else None

    def take(self, want=None):
        tok = self.t[self.i]
        if want is not None and tok != want:
            raise ValueError(f"ron_lite: expected {want!r}, found {tok!r} (token {self.i})")
        self.i += 1
        return tok

    def value(self):
        tok = self.peek()
        if tok == "(":
            return self.paren()
        if tok == "[":
            self.take("[")
            items = []
            while self.peek() != "]":
                items.append(self.value())
                if self.peek() == ",":
                    self.take(",")
            self.take("]")
            return items
        if tok == "{":
            self.take("{")
            out = {}
            while self.peek() != "}":
                k = self.value()
                self.take(":")
                out[k] = self.value()
                if self.peek() == ",":
                    self.take(",")
            self.take("}")
            return out
        tok = self.take()
        if tok.startswith('"'):
            return bytes(tok[1:-1], "utf-8").decode("unicode_escape")
        if tok in ("true", "false"):
            return tok == "true"
        if tok == "None":
            return None
        if re.match(r"-?(\d|\.\d)", tok):
            return float(tok) if any(c in tok for c in ".eE") else int(tok)
        if self.peek() == "(":  # Some(x), a named struct or a tuple variant
            inner = self.paren()
            return inner[0] if tok == "Some" and isinstance(inner, list) and len(inner) == 1 else inner
        return tok  # a unit variant

    def paren(self):
        self.take("(")
        if self.peek() == ")":
            self.take(")")
            return []
        if re.match(r"[A-Za-z_]", self.peek() or "") and self.peek(1) == ":":
            out = {}
            while self.peek() != ")":
                k = self.take()
                self.take(":")
                out[k] = self.value()
                if self.peek() == ",":
                    self.take(",")
            self.take(")")
            return out
        items = []
        while self.peek() != ")":
            items.append(self.value())
            if self.peek() == ",":
                self.take(",")
        self.take(")")
        return items


def loads(text):
    r = _Reader(_tokens(text))
    if re.match(r"[A-Za-z_]", r.peek() or "") and r.peek(1) == "(":
        r.take()  # a top-level struct name
    return r.value()


def load(path):
    with open(path, encoding="utf-8") as f:
        return loads(f.read())
