"""One-off pre/post differential of the TimeTravel command line tool.

differential.py OLD_BINARY NEW_BINARY [--pilot]

Builds exactly 20,000 request byte strings from a fixed seed (the 70 lines of
fixtures/compat/generated-0-7.jsonl and every raw-fixture input first, then
seeded generated requests: about 75 percent valid-shaped and 25 percent
deliberately invalid or edge), runs each through both binaries and requires
byte-identical stdout, stderr and exit status. Writes nothing to disk.
Python 3 standard library only.
"""
import collections
import copy
import glob
import hashlib
import json
import os
import random
import struct
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor

SEED = 0xB5D1FF
TOTAL = 20000
WORKERS = 4
RUN_TIMEOUT = 20
TOTAL_LIMIT = 3000
CHUNK = 200

MIN_MINOR = {
    "grid": 1, "resolve": 2, "reexpress": 2, "locate": 3, "offset": 3,
    "window": 4, "count": 4, "phase": 4, "unphase": 4, "coincidence": 4,
}
OP_WEIGHTS = [
    ("grid", 14), ("resolve", 10), ("reexpress", 8), ("locate", 10),
    ("offset", 10), ("window", 12), ("count", 10), ("phase", 9),
    ("unphase", 9), ("coincidence", 8),
]
NOTES = ["whole", "half", "quarter", "eighth", "sixteenth", "thirty-second"]
DENOMS = [1, 2, 4, 8, 16, 32]
RATES = [8000, 22050, 44100, 48000, 48000, 48000, 88200, 96000, 96000, 192000]
UNITS = ["bars", "spans", "seconds", "whole-notes", "frames"]
DECIMAL_TEMPOS = ["120", "128", "90", "60.5", "133.3", "95.5", "240", "72.25",
                  "100.125", "45", "200", "97", "0120", "120.0", "1000.5", "999999", "0.5"]


class Raw(str):
    """A token written exactly as is (a number spelling such as 1e0)."""


class Pairs(tuple):
    """An object written from (key, value) pairs, so a key can repeat."""


def dump(v, rng=None, pretty=False):
    def gap():
        return rng.choice(["", " ", "\n", "\t", "\r\n", " \n  "]) if pretty else ""

    def rec(x):
        if isinstance(x, Raw):
            return str(x)
        if isinstance(x, (dict, Pairs)):
            items = x.items() if isinstance(x, dict) else x
            body = ("," + gap()).join(
                json.dumps(k) + gap() + ":" + gap() + rec(val) for k, val in items)
            return "{" + gap() + body + gap() + "}"
        if isinstance(x, list):
            return "[" + gap() + ("," + gap()).join(rec(e) for e in x) + gap() + "]"
        if x is None:
            return "null"
        if x is True:
            return "true"
        if x is False:
            return "false"
        if isinstance(x, float):
            return repr(x)
        if isinstance(x, int):
            return str(x)
        return json.dumps(x)

    return rec(v)


def frac(n, d):
    return {"numerator": str(n), "denominator": str(d)}


def gen_tempo(rng, minor):
    r = rng.random()
    if minor >= 5 and r < 0.3:
        q = rng.choice([1, 2, 3, 3, 7, 9, 10, 11, 16, 30, 49, 1000])
        p = max(1, int(q * rng.uniform(40, 260)) + rng.randint(0, 2))
        if rng.random() < 0.15:
            k = rng.randint(2, 4)
            return "%d/%d" % (p * k, q * k)
        return "%d/%d" % (p, q)
    if r < 0.6:
        return rng.choice(DECIMAL_TEMPOS)
    whole = rng.randint(30, 300)
    if rng.random() < 0.5:
        return str(whole)
    return "%d.%s" % (whole, "".join(str(rng.randint(0, 9)) for _ in range(rng.randint(1, 3))))


def gen_definition(rng, minor):
    tempo = {"value": gen_tempo(rng, minor), "note": rng.choice(NOTES)}
    if rng.random() < 0.25:
        tempo["dotted"] = rng.choice([True, False])
    numerator = rng.choice([1, 2, 3, 3, 4, 4, 4, 5, 6, 7, 7, 9, 11, 12, 15, 32])
    remaining, grouping = numerator, []
    if rng.random() < 0.4:
        grouping = [1] * numerator
    else:
        while remaining:
            part = rng.randint(1, min(remaining, 4))
            grouping.append(part)
            remaining -= part
    return {
        "tempo": tempo,
        "meter": {"numerator": numerator, "denominator": rng.choice(DENOMS)},
        "beatGrouping": grouping,
    }


def gen_changes(rng, minor):
    out, bar = [], 2 + rng.randint(0, 3)
    for _ in range(rng.choice([1, 1, 2, 3, 4, 5, 6])):
        entry = {"at": {"bar": bar}}
        entry.update(gen_definition(rng, minor))
        out.append(entry)
        bar += rng.randint(1, 40)
    return out


def gen_coordinate(rng, minor, span_cap):
    r = rng.random()
    if minor >= 6 and r < 0.15:
        bar = rng.randint(-8, 0)
    elif r < 0.6:
        bar = rng.randint(1, 6)
    elif r < 0.95:
        bar = rng.randint(7, 300)
    else:
        bar = rng.choice([1000, 999999, 1010000])
    den = rng.randint(1, 12)
    num = rng.randint(0, den - 1)
    if rng.random() < 0.2:
        k = rng.randint(2, 3)
        num, den = num * k, den * k
    return {"bar": bar, "span": rng.randint(1, span_cap), "fraction": frac(num, den)}


def gen_frame(rng, minor, rate):
    if minor >= 6 and rng.random() < 0.2:
        return -rng.randint(1, 3 * rate)
    if rng.random() < 0.1:
        return rng.randint(0, 6) * rate // 2
    return rng.randint(0, 6 * rate)


def gen_remainder(rng):
    den = rng.randint(2, 13)
    return frac(rng.randint(0, den - 1), den)


def gen_seconds(rng, minor):
    sign = "-" if minor >= 6 and rng.random() < 0.2 else ""
    return frac(sign + str(rng.randint(0, 30)), rng.randint(1, 12))


def gen_instant(rng, minor, rate, span_cap):
    r = rng.random()
    if r < 0.5:
        return {"coordinate": gen_coordinate(rng, minor, span_cap)}
    if r < 0.8:
        inst = {"frame": str(gen_frame(rng, minor, rate))}
        if rng.random() < 0.5:
            inst["remainder"] = gen_remainder(rng)
        return inst
    return {"seconds": gen_seconds(rng, minor)}


def gen_cycle(rng, unit=None):
    unit = unit or rng.choice(UNITS)
    if unit == "frames":
        return {"amount": frac(rng.randint(100, 100000), rng.choice([1, 1, 2])), "unit": unit}
    return {"amount": frac(rng.randint(1, 9), rng.randint(1, 8)), "unit": unit}


def gen_divisions(rng, low=0):
    n = rng.choice([0, 1, 1, 2, 2, 3])
    n = max(n, low)
    return [rng.choice([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 16]) for _ in range(n)]


def gen_valid(rng):
    names = [o for o, _ in OP_WEIGHTS]
    op = rng.choices(names, weights=[w for _, w in OP_WEIGHTS])[0]
    lo = MIN_MINOR[op]
    minor = rng.choice(list(range(lo, 8)) + [7, 7])
    base = gen_definition(rng, minor)
    rate = rng.choice(RATES)
    req = {"version": "0.%d" % minor}
    if op != "grid" or (minor >= 2 and rng.random() < 0.5):
        req["operation"] = op
    req.update(base)
    req["sampleRate"] = rate
    span_cap = len(base["beatGrouping"])
    if minor >= 7 and rng.random() < 0.7:
        changes = gen_changes(rng, minor) if rng.random() > 0.1 else []
        req["changes"] = changes
        for c in changes:
            span_cap = min(span_cap, len(c["beatGrouping"]))
    rounding = rng.random() < 0.3

    if op == "grid":
        r = rng.random()
        if minor >= 6 and r < 0.15:
            start = rng.randint(-999, 0)
        elif r < 0.85:
            start = rng.randint(1, 12)
        else:
            start = rng.choice([199, 5000, 999990])
        req["startBar"] = start
        req["barCount"] = rng.randint(1, 3)
        req["divisions"] = gen_divisions(rng)
        if rounding:
            req["frameRounding"] = "nearest"
    elif op == "resolve":
        req["points"] = [gen_coordinate(rng, minor, span_cap) for _ in range(rng.randint(0, 4))]
        if rng.random() < 0.7:
            req["divisions"] = gen_divisions(rng)
        if rounding:
            req["frameRounding"] = "nearest"
    elif op == "reexpress":
        pts = []
        for _ in range(rng.randint(1, 4)):
            if rng.random() < 0.6:
                pts.append({"coordinate": gen_coordinate(rng, minor, span_cap)})
            else:
                p = {"frame": str(gen_frame(rng, minor, rate))}
                if rng.random() < 0.5:
                    p["remainder"] = gen_remainder(rng)
                pts.append(p)
        req["points"] = pts
        req["sampleRates"] = [rng.choice(RATES) for _ in range(rng.randint(1, 3))]
        if rounding:
            req["frameRounding"] = "nearest"
    elif op == "locate":
        times = []
        for _ in range(rng.randint(1, 4)):
            if rng.random() < 0.75:
                t = {"frame": str(gen_frame(rng, minor, rate))}
                if rng.random() < 0.6:
                    t["remainder"] = gen_remainder(rng)
            else:
                t = {"seconds": gen_seconds(rng, minor)}
            times.append(t)
        req["times"] = times
        req["divisions"] = gen_divisions(rng)
        if rounding:
            req["frameRounding"] = "nearest"
    elif op == "offset":
        items = []
        for _ in range(rng.randint(1, 3)):
            unit = rng.choice(UNITS)
            if unit == "frames":
                amount = frac(rng.randint(-5000, 60000), 1)
            else:
                amount = frac(rng.randint(-4, 12), rng.randint(1, 8))
            items.append({"from": gen_coordinate(rng, minor, span_cap),
                          "by": {"amount": amount, "unit": unit}})
        req["items"] = items
        req["divisions"] = gen_divisions(rng)
        if rounding:
            req["frameRounding"] = "nearest"
    elif op in ("window", "count"):
        first = gen_frame(rng, minor, rate)
        length = rng.choice([1, 10, rate // 10, rate // 2, rate, 2 * rate, 3 * rate])
        req["window"] = {"firstFrame": str(first), "endFrameExclusive": str(first + length)}
        req["divisions"] = gen_divisions(rng, 1)
        req["assign"] = rng.choice(["time", "nearest-frame"])
    elif op == "phase":
        req["cycleLength"] = gen_cycle(rng)
        req["points"] = [gen_instant(rng, minor, rate, span_cap) for _ in range(rng.randint(1, 4))]
        if rng.random() < 0.4:
            req["anchor"] = gen_instant(rng, minor, rate, span_cap)
        if rng.random() < 0.15:
            req["divisions"] = gen_divisions(rng)
    elif op == "unphase":
        req["cycleLength"] = gen_cycle(rng)
        items = []
        for _ in range(rng.randint(1, 4)):
            den = rng.randint(1, 10)
            items.append({"cycle": str(rng.randint(-20, 40)), "phase": frac(rng.randint(0, den - 1), den)})
        req["items"] = items
        if rng.random() < 0.4:
            req["anchor"] = gen_instant(rng, minor, rate, span_cap)
        if rng.random() < 0.15:
            req["divisions"] = gen_divisions(rng)
        if rounding:
            req["frameRounding"] = "nearest"
    else:
        shared = rng.choice(UNITS) if rng.random() < 0.9 else None
        req["cycleLengths"] = [gen_cycle(rng, shared) for _ in range(rng.randint(1, 4))]
        if rng.random() < 0.6:
            req["count"] = rng.randint(1, 6)
        if rng.random() < 0.4:
            req["anchor"] = gen_instant(rng, minor, rate, span_cap)
        if rng.random() < 0.15:
            req["divisions"] = gen_divisions(rng)
        if rounding:
            req["frameRounding"] = "nearest"
    return req, op, minor


EDGE = [
    None, True, False, 0, -1, 1, 2, 31, 32, 33, 64, 65, 255, 256, 257, 1000, 1001,
    10000, 10001, 999999, 1000000, 1000001, 1010000, 1010001, 2 ** 31, 2 ** 63,
    10 ** 30, -10 ** 30, Raw("1.0"), Raw("1e0"), Raw("-0"), Raw("01"), Raw("1.5"),
    Raw("4.8e4"), 1.5, "", "0", "-1", "01", "+1", "1/2", "abc", "0.0", "0/1", "1/0",
    "-0", "170141183460469231731687303715884105727",
    "170141183460469231731687303715884105728", "99999999999999999999999",
    [], {}, [1], {"a": 1}, "\u00e9", "\u0000",
]
BAD_VERSIONS = ["0.8", "99", "99.0", "0.10", "1.0", "0.0", "0", "0.7.0", "", "abc",
                " 0.7", "0.07", "0.70", 0.7, 7, None, True, ["0.7"], "0.-1", "0.1e0", "00.7"]
BAD_OPERATIONS = ["Grid", "GRID", "grids", "", "scan", "window ", "reexpresss", "grid\u0000",
                  None, 1, True, [], ["grid"], {}, "phase,unphase"]
BAD_TEMPOS = ["0000000120", "1e2", ".5", "5.", "1/0", "0/3", "-1", "+120", "0", "0.0000000",
              "120 ", " 120", "1,5", "12/3/4", "/3", "3/", "0000000000001/3", "1/00000000",
              "1234567", "0.1234567", "400/-3", "400.5/3", "", "abc", "٣٠"]
TOP_FIELDS = ["version", "operation", "tempo", "meter", "beatGrouping", "sampleRate",
              "changes", "startBar", "barCount", "divisions", "frameRounding", "points",
              "sampleRates", "times", "items", "window", "assign", "cycleLength",
              "cycleLengths", "anchor", "count"]


def nodes(v, out):
    if isinstance(v, dict):
        for k in list(v.keys()):
            out.append((v, k))
            nodes(v[k], out)
    elif isinstance(v, list):
        for i in range(len(v)):
            out.append((v, i))
            nodes(v[i], out)


def mutate_generic(rng, req):
    found = []
    nodes(req, found)
    if not found:
        return
    c, k = rng.choice(found)
    action = rng.choice(["edge", "edge", "delete", "unknown", "perturb", "perturb", "dup", "grow"])
    value = c[k]
    if action == "edge":
        c[k] = rng.choice(EDGE)
    elif action == "delete":
        if isinstance(c, dict):
            del c[k]
        else:
            c.pop(k)
    elif action == "unknown":
        target = value if isinstance(value, dict) else (c if isinstance(c, dict) else req)
        target[rng.choice(["bogus", "operation2", "Version", "startbar", "x"])] = rng.choice([1, "x", None])
    elif action == "perturb":
        if isinstance(value, bool):
            c[k] = not value
        elif isinstance(value, int):
            c[k] = rng.choice([0, -1, value + 1, value - 1, value * 1000, 2 ** 31, 2 ** 64, -value])
        elif isinstance(value, str):
            c[k] = rng.choice([value + "0", "0" + value, value[:-1], value.upper(), " " + value,
                               value + " ", "-" + value, value + "x", value * 3])
        elif isinstance(value, list):
            if value:
                value.reverse()
            else:
                value.append(rng.choice(EDGE))
        else:
            c[k] = rng.choice(EDGE)
    elif action == "dup":
        if isinstance(value, dict) and value:
            key = rng.choice(list(value.keys()))
            c[k] = Pairs(list(value.items()) + [(key, rng.choice(EDGE))])
        else:
            c[k] = rng.choice(EDGE)
    elif action == "grow":
        if isinstance(value, list) and value:
            target = rng.choice([65, 257, 1025, 17, 9])
            while len(value) < target:
                value.append(copy.deepcopy(value[0]))
        else:
            c[k] = [1] * rng.choice([65, 257])


def mutate_targeted(rng, req, minor, op):
    which = rng.randint(0, 13)
    if which == 0:
        req["version"] = rng.choice(BAD_VERSIONS)
    elif which == 1:
        req["operation"] = rng.choice(BAD_OPERATIONS + [o for o, _ in OP_WEIGHTS])
    elif which in (2, 3):
        lower = [m for m in range(1, 8) if m < MIN_MINOR[op]] or [1, 2, 3]
        req["version"] = "0.%d" % rng.choice(lower)
        if "operation" not in req and rng.random() < 0.5:
            req["operation"] = op
    elif which == 4:
        if minor < 7:
            req["changes"] = gen_changes(rng, 7)
        else:
            req["changes"] = rng.choice([
                gen_changes(rng, 7) * 50 + gen_changes(rng, 7),
                [{"at": {"bar": rng.choice([0, 1, -1, 1010001, "2", 2.0])},
                  **gen_definition(rng, 7)}],
                [{"at": {"bar": 5}, **gen_definition(rng, 7)},
                 {"at": {"bar": 3}, **gen_definition(rng, 7)}],
                [{"at": {"bar": 5}, "tempo": {"value": "120", "note": "quarter"}}],
                [{"at": {"bar": 5}, **gen_definition(rng, 7), "extra": 1}],
                None, {}, "x", [None], [[]],
            ])
            if rng.random() < 0.3:
                req["changes"] = [copy.deepcopy(req["changes"][0]) if req["changes"] and
                                  isinstance(req["changes"], list) and isinstance(req["changes"][0], dict)
                                  else {"at": {"bar": 2}, **gen_definition(rng, 7)}] * 257
                for n, entry in enumerate(req["changes"]):
                    if isinstance(entry, dict):
                        req["changes"][n] = copy.deepcopy(entry)
                        req["changes"][n]["at"] = {"bar": 2 + n}
    elif which == 5:
        key = rng.choice(["version", "tempo", "meter", "beatGrouping", "sampleRate"])
        req.pop(key, None)
    elif which == 6:
        req[rng.choice(["bogus", "Version", "start_bar", "extra"])] = rng.choice([1, "x", None, []])
        if isinstance(req.get("tempo"), dict) and rng.random() < 0.5:
            req["tempo"]["bogus"] = 1
    elif which == 7:
        if isinstance(req.get("tempo"), dict):
            req["tempo"]["value"] = rng.choice(BAD_TEMPOS)
    elif which == 8:
        req["sampleRate"] = rng.choice([0, -1, 1000001, 99999999999999999999999, 1.5, "48000", None, Raw("4.8e4"), Raw("48000.0")])
    elif which == 9:
        meter = req.get("meter")
        if isinstance(meter, dict):
            meter["numerator"] = rng.choice([0, 33, -1, "4", None, 2 ** 40])
            if rng.random() < 0.4:
                meter["denominator"] = rng.choice([0, 3, 5, 6, 64, "4", None])
        if rng.random() < 0.5:
            req["beatGrouping"] = rng.choice([[], [0, 4], [1, 1, 1], [2, 2, 2, 2, 2], [1, -1, 4], [1.5, 2.5], [None], "1,1,1,1", [1] * 40])
    elif which == 10:
        req["divisions"] = rng.choice([[1] * 65, list(range(1, 65)), [0], [1000001], [-1], [2, 2, 2], [1, 1], [3.0], ["3"], None, 5, [5, 6, 5]])
    elif which == 11:
        if minor < 5 and isinstance(req.get("tempo"), dict):
            req["tempo"]["value"] = rng.choice(["400/3", "800/6", "120/1"])
        else:
            req["tempo"] = rng.choice(["120", [], None, {"value": 120, "note": "quarter"}, {"value": "120"}, {"note": "quarter"}, {"value": "120", "note": "Quarter"}, {"value": "120", "note": "quarter", "dotted": "yes"}])
    elif which == 12:
        if op == "grid":
            req["startBar"] = rng.choice([0, -999, -1000, 1000000, 1000001, -1, "1", 1.0, None, 1010000])
            req["barCount"] = rng.choice([0, 10000, 10001, -1, "3", None, 3.0])
        else:
            mutate_generic(rng, req)
    else:
        if op in ("window", "count") and isinstance(req.get("window"), dict):
            req["window"] = rng.choice([
                {"firstFrame": "10", "endFrameExclusive": "5"},
                {"firstFrame": "-1", "endFrameExclusive": "5"},
                {"firstFrame": "+1", "endFrameExclusive": "5"},
                {"firstFrame": "0", "endFrameExclusive": "0"},
                {"firstFrame": "0", "endFrameExclusive": "999999999999999"},
                {"firstFrame": 0, "endFrameExclusive": 5},
                {"firstFrame": "0"},
            ])
            if rng.random() < 0.4:
                req["assign"] = rng.choice(["Time", "frame", "", None, "nearest"])
        else:
            mutate_generic(rng, req)


def text_level(rng, req, minor, op):
    text = dump(req, rng, rng.random() < 0.3)
    b = text.encode("utf-8")
    which = rng.randint(0, 17)
    if which == 0:
        return b[:rng.randint(0, max(0, len(b) - 1))]
    if which == 1 and b:
        i = rng.randrange(len(b))
        return b[:i] + b[i + 1:]
    if which == 2:
        i = rng.randint(0, len(b))
        return b[:i] + bytes([rng.choice(b'{}[],:"\\ \t\n\x00\xff0-e.')]) + b[i:]
    if which == 3:
        return b + rng.choice([b"x", b"{}", b"\n\n", b" \t", b"\x00", b",", b"}", b'{"version":"0.7"}'])
    if which == 4:
        return b"\xef\xbb\xbf" + b
    if which == 5:
        return rng.choice([b"", b" ", b"\n", b"\t\r\n", b"null", b"[]", b"42", b'"x"', b"{}", b"{",
                           b"[{}]", b"true", b'{"version":', b'{"version":"0.7"}', b"{,}", b"{\"a\"}",
                           b'{"version":"0.7",}', b"\x00", b"nul", b"-", b"1e999"])
    if which == 6:
        return rng.randbytes(rng.randint(1, 60))
    if which == 7:
        return b'{"version":"0.7","x":"\xff\xfe"}'
    if which == 8:
        d = rng.randint(58, 70)
        return (b'{"version":"%s","operation":"%s","x":' % (req["version"].encode() if isinstance(req.get("version"), str) else b"0.7", op.encode())
                + b"[" * d + b"]" * d + b"}")
    if which == 9:
        size = rng.choice([1048576, 1048577, 1048576 + 5])
        head = b'{"version":"0.7","pad":"'
        tail = b'"}'
        return head + b"x" * (size - len(head) - len(tail) + rng.choice([0, 1])) + tail
    if which == 10:
        key = rng.choice(list(req.keys())) if req else "version"
        spliced = json.dumps(key) + ":" + dump(rng.choice(EDGE))
        return b"{" + spliced.encode() + b"," + b[1:]
    if which == 11:
        return text.replace('"', "'", rng.randint(1, 4)).encode()
    if which == 12:
        return text.replace(":", "=", 1).encode()
    if which == 13:
        return text.replace("0.7", "0.7\u00e9", 1).encode("utf-8") if "0.7" in text else b + b"\xc3"
    if which == 14:
        return text.replace('"version"', '"vers\\u0069on"', 1).encode()
    if which == 15:
        return ("\ufeff" + text).encode("utf-16")
    if which == 16:
        return text.encode("utf-8").replace(b'"', b'\\"', 1)
    return b"\xc3\x28" + b


def make_request(rng):
    r = rng.random()
    req, op, minor = gen_valid(rng)
    label = (op, "0.%d" % minor)
    if r < 0.75:
        if rng.random() < 0.12:
            keys = list(req.keys())
            rng.shuffle(keys)
            req = {k: req[k] for k in keys}
        return dump(req, rng, rng.random() < 0.15).encode("utf-8"), label, "valid"
    if rng.random() < 0.72:
        for _ in range(rng.choice([1, 1, 1, 2])):
            if rng.random() < 0.45:
                mutate_targeted(rng, req, minor, op)
            else:
                mutate_generic(rng, req)
        return dump(req, rng, rng.random() < 0.1).encode("utf-8"), label, "invalid"
    return text_level(rng, req, minor, op), label, "invalid"


def label_of(data):
    try:
        d = json.loads(data.decode("utf-8"))
    except Exception:
        return ("(not-json)", "(none)")
    if not isinstance(d, dict):
        return ("(not-object)", "(none)")
    op = d.get("operation", "grid")
    v = d.get("version")
    return (op if isinstance(op, str) else "(bad-op)", v if isinstance(v, str) else "(bad-version)")


def fixed_requests():
    out = []
    for line in open("fixtures/compat/generated-0-7.jsonl", "rb").read().split(b"\n"):
        if line.strip():
            out.append((line, label_of(line), "compat-0-7"))
    n_compat = len(out)
    files = sorted(glob.glob("fixtures/raw/*.json") + glob.glob("fixtures/contract-0.*/raw/*.json"))
    for f in files:
        inp = json.load(open(f))["input"]
        data = bytes.fromhex(inp["bytesHex"]) if "bytesHex" in inp else inp["text"].encode("utf-8")
        out.append((data, label_of(data), "raw-fixture"))
    return out, n_compat


def build_requests():
    rng = random.Random(SEED)
    reqs, n_compat = fixed_requests()
    n_fixed = len(reqs)
    while len(reqs) < TOTAL:
        reqs.append(make_request(rng))
    return reqs, n_compat, n_fixed


def run(binary, data):
    try:
        p = subprocess.run([binary], input=data, capture_output=True, timeout=RUN_TIMEOUT)
        return p.returncode, p.stdout, p.stderr
    except subprocess.TimeoutExpired:
        return "TIMEOUT", b"", b""


def job(args):
    index, data, old_bin, new_bin = args
    old = run(old_bin, data)
    new = run(new_bin, data)
    return index, old, new


def main():
    old_bin, new_bin = sys.argv[1], sys.argv[2]
    pilot = "--pilot" in sys.argv
    started = time.time()
    reqs, n_compat, n_fixed = build_requests()
    assert len(reqs) == TOTAL
    req_digest = hashlib.sha256()
    for i, (data, _, _) in enumerate(reqs):
        req_digest.update(struct.pack(">QQ", i, len(data)) + data)
    print("requests: %d (compat 0.7 lines %d, fixture raw inputs %d, generated %d)"
          % (len(reqs), n_compat, n_fixed - n_compat, len(reqs) - n_fixed))
    print("request-set sha256: " + req_digest.hexdigest())
    sys.stdout.flush()

    indexes = range(0, TOTAL, 40) if pilot else range(TOTAL)
    answer_digest = hashlib.sha256()
    mismatches, mismatch_count, timeouts = [], 0, 0
    by_op = collections.defaultdict(lambda: [0, 0])
    by_ver = collections.defaultdict(lambda: [0, 0])
    by_cell = collections.defaultdict(lambda: [0, 0])
    by_tag = collections.defaultdict(lambda: [0, 0])
    rules = collections.Counter()
    exits = collections.Counter()
    done = 0

    with ThreadPoolExecutor(max_workers=WORKERS) as pool:
        index_list = list(indexes)
        for start in range(0, len(index_list), CHUNK):
            if time.time() - started > TOTAL_LIMIT:
                print("TOTAL TIME LIMIT REACHED after %d requests" % done)
                mismatch_count += 1
                break
            chunk = [(i, reqs[i][0], old_bin, new_bin) for i in index_list[start:start + CHUNK]]
            for index, old, new in pool.map(job, chunk):
                done += 1
                _, (op, ver), tag = reqs[index]
                rc, out, err = new
                if old[0] == "TIMEOUT" or rc == "TIMEOUT":
                    timeouts += 1
                if old != new:
                    mismatch_count += 1
                    if len(mismatches) < 5:
                        mismatches.append((index, old[0], rc, old[1][:40].hex(), out[:40].hex(),
                                           old[2][:40].hex(), err[:40].hex()))
                code = 0 if rc == 0 else 1
                for table, key in ((by_op, op), (by_ver, ver), (by_cell, (op, ver)), (by_tag, tag)):
                    table[key][code] += 1
                exits[rc] += 1
                if rc != 0:
                    try:
                        e = json.loads(err.decode("utf-8"))
                        rules[(e.get("code"), e.get("rule", e.get("limit", {}).get("name") if isinstance(e.get("limit"), dict) else None))] += 1
                    except Exception:
                        rules[("(unparsed stderr)", None)] += 1
                status = rc if isinstance(rc, int) else -999
                answer_digest.update(struct.pack(">QqQ", index, status, len(out)) + out)

    wall = time.time() - started
    print("compared: %d requests, mismatches: %d, timeouts: %d" % (done, mismatch_count, timeouts))
    for m in mismatches:
        print("MISMATCH index=%d old_rc=%s new_rc=%s stdout old=%s new=%s stderr old=%s new=%s" % m)
    print("exit statuses (new binary): " + ", ".join("%s: %d" % kv for kv in sorted(exits.items(), key=str)))
    print("per operation (result / error):")
    for op in sorted(by_op, key=lambda o: (o not in MIN_MINOR, o)):
        print("  %-14s %6d / %6d" % (op, by_op[op][0], by_op[op][1]))
    print("per version (result / error):")
    for v in sorted(by_ver):
        print("  %-14s %6d / %6d" % (v, by_ver[v][0], by_ver[v][1]))
    print("per tag (result / error):")
    for t in sorted(by_tag):
        print("  %-14s %6d / %6d" % (t, by_tag[t][0], by_tag[t][1]))
    print("operation x version (result/error):")
    versions = ["0.%d" % m for m in range(1, 8)]
    print("  %-12s" % "" + "".join("%12s" % v for v in versions))
    for op in MIN_MINOR:
        print("  %-12s" % op + "".join("%12s" % ("%d/%d" % tuple(by_cell[(op, v)]) if (op, v) in by_cell else "-") for v in versions))
    print("top error code/rule pairs: " + "; ".join("%s=%d" % (k, n) for k, n in rules.most_common(30)))
    print("distinct code/rule pairs: %d" % len(rules))
    print("answer digest (new binary, sha256): " + answer_digest.hexdigest())
    print("wall time: %.1f s" % wall)
    print("RESULT: " + ("IDENTICAL" if mismatch_count == 0 and timeouts == 0 and (done == TOTAL or pilot) else "DIFFERENT"))
    sys.exit(0 if mismatch_count == 0 else 1)


if __name__ == "__main__":
    main()
