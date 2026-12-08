# Reference model of the hash-queue UTXO commitment.
# Experimental. Not a consensus change. Not a pin.
#
# The rules are the ones in Ori Newman's note of 6 December 2026
# (gist someone235/cdaec4cd48a3447621f0e70f77769bd0, revision
# 74d6ca6d24212c0c643fa19bba76a70c597f8487), read with Michael Sutton's
# corrections the same day:
#   - spending B appends a removal of B; outputs created by that
#     transaction are new outpoints
#   - an inspected creation is not always dropped, so the bound is
#     2N+2 rather than the live set itself
#   - six inspections are the constant that closes that bound
#
# Hashing follows the note's reference model: SHA-384 for records,
# links, and the root, with distinct tags. That is not a choice of
# Kaspa header hash. The note's BLAKE2b-256-over-BLAKE2b-384 option
# is a different root.
#
# Run: python quhash/queue.py

import hashlib
import random
import sys

INSPECT = 6
RECORD_TAG = b"QH/record"
LINK_TAG = b"QH/link"
INIT_TAG = b"QH/init"
ROOT_TAG = b"QH/root"
PLUS = b"\x01"
MINUS = b"\x00"


def _sha384(parts):
    h = hashlib.sha384()
    for part in parts:
        h.update(part)
    return h.digest()


def _link(prev, event):
    return _sha384([LINK_TAG, prev, event])


def record_digest(outpoint, payload=b""):
    """Stand-in for the consensus encoding of an outpoint and its UTXO entry.

    The integer outpoint is not a Kaspa outpoint. Two different pairs hash
    apart, which is the only property the queue rules use.
    """
    if not isinstance(payload, bytes):
        raise TypeError("payload must be bytes")
    return _sha384(
        [
            RECORD_TAG,
            outpoint.to_bytes(8, "big"),
            len(payload).to_bytes(4, "big"),
            payload,
        ]
    )


def event_bytes(op, digest):
    if op not in ("+", "-"):
        raise ValueError(op)
    if len(digest) != 48:
        raise ValueError("record digest must be 48 bytes")
    return (PLUS if op == "+" else MINUS) + digest


def live_digests(events):
    """A coin is live exactly when its last queued entry is a creation."""
    last = {}
    for op, digest in events:
        last[digest] = op
    return {digest for digest, op in last.items() if op == "+"}


class Queue:
    def __init__(self, inspect=INSPECT):
        if inspect < 1:
            raise ValueError("inspect must be positive")
        self.inspect = inspect
        self.events = []
        self.head = _sha384([INIT_TAG])
        self.tail = self.head
        self.by_outpoint = {}
        self.created = set()
        self.spent = set()
        self._appended = []
        self._popped = []

    def copy(self):
        other = Queue(self.inspect)
        other.events = list(self.events)
        other.head = self.head
        other.tail = self.tail
        other.by_outpoint = dict(self.by_outpoint)
        other.created = set(self.created)
        other.spent = set(self.spent)
        other._appended = list(self._appended)
        other._popped = list(self._popped)
        return other

    def __len__(self):
        return len(self.events)

    def live_count(self):
        return len(self.by_outpoint)

    def root(self):
        return _sha384(
            [ROOT_TAG, self.head, len(self.events).to_bytes(8, "big"), self.tail]
        )

    def create(self, outpoint, payload=b""):
        if outpoint in self.created:
            raise ValueError("a coin is created once")
        digest = record_digest(outpoint, payload)
        if digest in self.by_outpoint or any(d == digest for _, d in self.events):
            raise ValueError("record digest collision in this model")
        self.created.add(outpoint)
        self.by_outpoint[outpoint] = digest
        self._append("+", digest)
        self.check_structure()
        return digest

    def spend(self, outpoint):
        if outpoint not in self.by_outpoint:
            raise ValueError("only a live coin can be spent")
        digest = self.by_outpoint.pop(outpoint)
        self.spent.add(outpoint)
        self._append("-", digest)
        self._clean()
        self.check_structure()
        return digest

    def apply_block(self, removals, additions):
        """Net removals, then net additions, each in outpoint order.

        A removal is the outpoint. An addition is (outpoint, payload).
        Coins created and spent inside the same block are in neither list.
        """
        for outpoint in sorted(removals):
            self.spend(outpoint)
        for outpoint, payload in sorted(additions, key=lambda item: item[0]):
            self.create(outpoint, payload)

    def _append(self, op, digest):
        encoded = event_bytes(op, digest)
        self.tail = _link(self.tail, encoded)
        self.events.append((op, digest))
        self._appended.append(encoded)

    def _clean(self):
        width = min(self.inspect, len(self.events))
        prefix = self.events[:width]
        rest = self.events[width:]
        # Removals are read from the queue as it stands after the append,
        # including removals that this pass itself will drop. A creation is
        # dropped when its removal is anywhere in that queue.
        removals = {digest for op, digest in self.events if op == "-"}
        rotated = []
        for op, digest in prefix:
            encoded = event_bytes(op, digest)
            self.head = _link(self.head, encoded)
            self._popped.append(encoded)
            if op == "+":
                if digest not in removals:
                    rotated.append(digest)
        self.events = rest
        for digest in rotated:
            self._append("+", digest)

    def check(self):
        self.check_structure()
        self._check_hashes()

    def check_structure(self):
        self._check_order()
        got = live_digests(self.events)
        want = set(self.by_outpoint.values())
        if got != want:
            raise AssertionError("last-sign live set does not match the UTXO view")
        # The note proves 2N+2 for a window of six. A smaller window is
        # measured by the search below; it is not assumed to hold.
        n = len(want)
        if self.inspect >= INSPECT and len(self.events) > 2 * n + 2:
            raise AssertionError(
                f"queue {len(self.events)} exceeds 2*{n}+2"
            )

    def _check_order(self):
        positions = {}
        for index, (op, digest) in enumerate(self.events):
            positions.setdefault(digest, []).append((index, op))
        for digest, hits in positions.items():
            if len(hits) > 2:
                raise AssertionError("more than two entries for one record")
            ops = [op for _, op in hits]
            if ops.count("+") > 1 or ops.count("-") > 1:
                raise AssertionError("repeated sign for one record")
            if ops == ["-", "+"]:
                raise AssertionError("removal sits in front of its creation")
            if ops == ["+"] and digest not in set(self.by_outpoint.values()):
                raise AssertionError("queued creation missing from the live view")
            if ops == ["-"]:
                # The creation was already retired. The removal is waiting.
                pass

    def _check_hashes(self):
        start = _sha384([INIT_TAG])
        tail = start
        for encoded in self._appended:
            tail = _link(tail, encoded)
        head = start
        for encoded in self._popped:
            head = _link(head, encoded)
        if tail != self.tail or head != self.head:
            raise AssertionError("incremental link hash diverged from the logs")


def _symbols(queue, names):
    text = []
    for op, digest in queue.events:
        for outpoint, name in names.items():
            if record_digest(outpoint) == digest:
                text.append(("-" if op == "-" else "+") + name)
                break
    return " ".join(text)


def check_spending_b_is_not_renamed_to_f():
    """Spending B appends a removal. F is a later creation with a new outpoint.

    On a short queue the same pass retires both of B's entries, so the
    removal is in the pop log rather than still sitting in the queue.
    With a longer queue the removal is still there after the pass, and
    it is still not F.
    """
    short = Queue()
    short.create(1)
    short.apply_block([1], [(2, b"")])
    if 1 in short.by_outpoint or 2 not in short.by_outpoint:
        raise AssertionError("B should be gone and F should be live")
    if record_digest(1) == record_digest(2):
        raise AssertionError("distinct outpoints collided")
    retired = set(short._popped)
    if event_bytes("-", record_digest(1)) not in retired:
        raise AssertionError("the short queue never popped B's removal")
    if event_bytes("+", record_digest(2)) in retired:
        raise AssertionError("F was treated as part of B's retirement")
    if short.events != [("+", record_digest(2))]:
        raise AssertionError("the short queue should hold only the new coin")

    names = {0: "A", 1: "B", 2: "C", 3: "D", 4: "E", 5: "G", 6: "F"}
    long = Queue()
    for i in range(6):
        long.create(i)
    long.apply_block([1], [(6, b"")])
    rendered = _symbols(long, names)
    # -B was past the six creations, so it stays. The five surviving
    # creations from that window rotate behind it. F is appended after.
    if rendered != "-B +A +C +D +E +G +F":
        raise AssertionError(rendered)
    if 1 in long.by_outpoint or 6 not in long.by_outpoint:
        raise AssertionError(sorted(long.by_outpoint))
    return rendered


def check_agang_window():
    """The removal does not have to sit inside the six.

    Append -B first. +B is inside the six, -B remains later in the queue,
    so +B is dropped. The other five creations are rotated, not dropped.
    """
    names = {i: chr(ord("A") + i) for i in range(8)}
    q = Queue()
    for i in range(8):
        q.create(i)
    q.spend(1)
    rendered = _symbols(q, names)
    expect = "+G +H -B +A +C +D +E +F"
    if rendered != expect:
        raise AssertionError(f"{rendered} != {expect}")
    if set(q.by_outpoint) != {0, 2, 3, 4, 5, 6, 7}:
        raise AssertionError(sorted(q.by_outpoint))
    return rendered


def check_inspected_creation_can_survive():
    q = Queue()
    for i in range(8):
        q.create(i)
    # Spend H, which is not in the first six. Those six are still live.
    q.spend(7)
    rotated = [("+", record_digest(i)) for i in range(6)]
    # The six inspected creations were live, so they moved intact to the tail.
    # They were not consumed. H's creation and removal are still queued.
    if q.events[-6:] != rotated:
        raise AssertionError("the six live creations were not rotated intact")
    if q.events[:3] != [
        ("+", record_digest(6)),
        ("+", record_digest(7)),
        ("-", record_digest(7)),
    ]:
        raise AssertionError("the uninspected tail of the old queue was not preserved")
    if 7 in q.by_outpoint:
        raise AssertionError("H should have been spent")


def check_same_set_different_roots():
    left = Queue()
    left.create(1)
    left.create(2)
    right = Queue()
    right.create(2)
    right.create(1)
    if set(left.by_outpoint) != set(right.by_outpoint):
        raise AssertionError("the live sets diverged")
    create_roots = (left.root(), right.root())
    if create_roots[0] == create_roots[1]:
        raise AssertionError("creation order should change the root")
    left.spend(1)
    right.spend(1)
    if set(left.by_outpoint) != set(right.by_outpoint):
        raise AssertionError("the live sets diverged after the spend")
    if left.root() == right.root():
        raise AssertionError("two histories of one set produced one root")
    return create_roots[0] != create_roots[1]


def check_block_order_is_removals_then_additions():
    q = Queue()
    q.create(2)
    q.create(5)
    # Addition 0 sorts before removal 5, and must still be applied second.
    q.apply_block([5], [(0, b"pay")])
    rendered_ops = [op for op, _ in q.events]
    # The removal is retired inside the same spend when the queue is short,
    # so the visible tail is the surviving creations, with the new one last.
    if q.events[-1] != ("+", record_digest(0, b"pay")):
        raise AssertionError("the addition was not applied after the removal")
    if 5 in q.by_outpoint or 0 not in q.by_outpoint or 2 not in q.by_outpoint:
        raise AssertionError(sorted(q.by_outpoint))
    return rendered_ops


def check_caller_order_inside_a_list_does_not_matter():
    a = Queue()
    b = Queue()
    for i in (1, 2, 3, 4):
        a.create(i)
        b.create(i)
    a.apply_block([3, 1], [(9, b""), (7, b"x")])
    b.apply_block([1, 3], [(7, b"x"), (9, b"")])
    if a.events != b.events or a.root() != b.root():
        raise AssertionError("outpoint order was not applied")


def check_opening_accepts_only_this_queue():
    q = Queue()
    for i in range(4):
        q.create(i)
    q.spend(2)
    claimed = (q.head, len(q.events), q.tail, q.root())
    again = _sha384(
        [ROOT_TAG, claimed[0], claimed[1].to_bytes(8, "big"), claimed[2]]
    )
    if again != claimed[3]:
        raise AssertionError("root formula does not match the stored root")
    if live_digests(q.events) != set(q.by_outpoint.values()):
        raise AssertionError("opening recovered the wrong set")
    # A different length, or a tail from another history, must miss this root.
    other = Queue()
    other.create(2)
    if other.root() == q.root():
        raise AssertionError("an unrelated queue collided")


def _run_schedule(inspect, steps, rng):
    q = Queue(inspect)
    next_id = 0
    worst = None
    witness = None
    for _ in steps:
        live = sorted(q.by_outpoint)
        roll = rng.randrange(5)
        if len(live) > 500:
            roll = 1
        if not live or roll == 0:
            q.create(next_id, rng.randbytes(8))
            next_id += 1
        elif roll == 1:
            q.spend(live[0])
        elif roll == 2:
            q.spend(live[-1])
        elif roll == 3 and len(live) > inspect:
            # Prefer a live coin sitting outside the inspection window.
            outside = [
                outpoint
                for outpoint in live
                if ("+", q.by_outpoint[outpoint]) not in q.events[:inspect]
            ]
            q.spend(outside[-1] if outside else live[-1])
        else:
            q.spend(rng.choice(live))
        slack = 2 * q.live_count() + 2 - len(q)
        if len(q) > 0 and (worst is None or slack < worst):
            worst = slack
            witness = (q.live_count(), len(q), slack)
        if slack < 0:
            return q, witness
    q.check()
    return q, witness


def _drive(inspect, plan):
    """Apply a named schedule. Return the tightest occupied slack and a break.

    Occupied means the queue is not empty. The empty queue has slack 2
    and is not interesting. A negative slack is a break of 2N+2.
    """
    q = Queue(inspect)
    next_id = 0
    best = None
    where = None
    for step, kind in enumerate(plan):
        live = sorted(q.by_outpoint)
        if kind == "fill" or not live:
            q.create(next_id)
            next_id += 1
        elif kind in ("drain", "oldest"):
            q.spend(live[0])
        elif kind == "outside":
            outside = [
                outpoint
                for outpoint in live
                if ("+", q.by_outpoint[outpoint]) not in q.events[: q.inspect]
            ]
            q.spend((outside or live)[-1])
        else:
            raise ValueError(kind)
        if len(q) == 0:
            continue
        slack = 2 * q.live_count() + 2 - len(q)
        if best is None or slack < best:
            best = slack
            where = (q.live_count(), len(q), step)
        if slack < 0:
            return best, where, False
    if q.inspect >= INSPECT:
        q.check()
    return best, where, True


def _long_plan():
    # Fill, then spend coins that sit outside the inspection window, then drain.
    return ["fill"] * 300 + ["outside"] * 300 + ["drain"] * 400


def search_bounds():
    """Window 6 stays inside the bound on these schedules. Window 5 does not."""
    report = {"window6_min_slack": None, "window6_at": None}

    def note(slack, where):
        if report["window6_min_slack"] is None or slack < report["window6_min_slack"]:
            report["window6_min_slack"] = slack
            report["window6_at"] = where

    for index in range(8):
        _q, witness = _run_schedule(6, range(1500), random.Random(index))
        if witness[0] != 0 or witness[1] != 0:
            note(witness[2], (witness[0], witness[1]))

    plans = [_long_plan(), ["fill"] * 80 + ["outside"] * 80]
    for n in (1, 2, 3, 7, 8, 64):
        plans.append(["fill"] * n + ["oldest"] * n)
    for plan in plans:
        best, where, ok = _drive(6, plan)
        if not ok:
            raise AssertionError((best, where))
        note(best, where[:2])

    broken, where, ok = _drive(5, _long_plan())
    if ok or broken != -1 or where != (48, 99, 551):
        raise AssertionError((broken, where, ok))
    report["window5_break"] = {
        "slack": broken,
        "live": where[0],
        "length": where[1],
        "step": where[2],
        "plan": "300 creates, then spends outside the window",
    }
    return report


def check_induction_arithmetic():
    """The constant 6 is the smallest window that closes the note's induction.

    d = floor(N/2)+1 spends ago there were at most N+d live coins, hence
    at most 2(N+d)+2 entries. That quantity is <= 6d for every N >= 0,
    and it is equal at N = 1 and N = 3. For a window of 5 the same
    quantity already exceeds 5d at those two sizes.
    """
    def gap(n, window):
        d = n // 2 + 1
        return window * d - (2 * (n + d) + 2)

    for n in range(0, 10_000):
        if gap(n, 6) < 0:
            raise AssertionError(n)
    if gap(1, 6) != 0 or gap(3, 6) != 0:
        raise AssertionError("expected equality at N=1 and N=3")
    if gap(1, 5) >= 0 or gap(3, 5) >= 0:
        raise AssertionError("window 5 should already fail the inequality")
    # 2d obsolete entries is at most N+2, with equality on even N.
    for n in range(0, 1000):
        d = n // 2 + 1
        if 2 * d > n + 2:
            raise AssertionError(n)
        if n % 2 == 0 and 2 * d != n + 2:
            raise AssertionError(n)


def main():
    check_induction_arithmetic()
    spent = check_spending_b_is_not_renamed_to_f()
    agang = check_agang_window()
    check_inspected_creation_can_survive()
    check_same_set_different_roots()
    check_block_order_is_removals_then_additions()
    check_caller_order_inside_a_list_does_not_matter()
    check_opening_accepts_only_this_queue()
    report = search_bounds()
    if report["window6_min_slack"] < 0:
        raise AssertionError(report)
    print("spending B leaves a removal and a new creation:", spent)
    print("after spending B in +A..+H:", agang)
    print(
        "window 6 tightest occupied slack:",
        report["window6_min_slack"],
        "at N,length =",
        report["window6_at"],
    )
    print("that is the slack of one live coin; these schedules did not get tighter")
    print("window 5 break:", report["window5_break"])
    print("checks passed")
    return report


if __name__ == "__main__":
    try:
        main()
    except Exception as exc:
        print(f"FAILED: {exc}", file=sys.stderr)
        raise
