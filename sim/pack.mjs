// Greedy block packing for the measured self-funded KOC2 payment.
// It does not talk to a node and it does not sign anything.
// Limits are the 2.1.0 block mass limits. The pay masses are the live ones
// from 2026-12-04 19 attempt 1. The stand-in sensor transaction is a model.

const LIMIT = { c: 500_000, t: 1_000_000, s: 500_000 };

const PAY = { name: "pay", rate: 22201, c: 12060, t: 38120, s: 8602 };

// Integer stand-in. 308 of them are close to a full chain block measured
// the same night (308 txs, compute 498,568, storage 39,399), not equal to it.
// Transient 1,051 is round(323,652 / 308) from the 18:48 node-log average.
// Transient 0 is the other case, so the model can show compute alone.
const CHEAP = { name: "cheap", rate: 2220, c: 1618, t: 1051, s: 128 };

function fits(used, tx) {
  return used.c + tx.c <= LIMIT.c && used.t + tx.t <= LIMIT.t && used.s + tx.s <= LIMIT.s;
}

function pack(groups) {
  const items = [];
  for (const g of groups) {
    for (let i = 0; i < g.n; i++) items.push(g.tx);
  }
  items.sort((a, b) => b.rate - a.rate || (a.name < b.name ? -1 : 1));
  const used = { c: 0, t: 0, s: 0 };
  const took = {};
  const skipped = {};
  let stop = null;
  for (const tx of items) {
    if (fits(used, tx)) {
      used.c += tx.c;
      used.t += tx.t;
      used.s += tx.s;
      took[tx.name] = (took[tx.name] || 0) + 1;
    } else {
      skipped[tx.name] = (skipped[tx.name] || 0) + 1;
      if (!stop) {
        const why = [];
        if (used.c + tx.c > LIMIT.c) why.push("compute");
        if (used.t + tx.t > LIMIT.t) why.push("transient");
        if (used.s + tx.s > LIMIT.s) why.push("storage");
        stop = { name: tx.name, why };
      }
    }
  }
  return { used, took, skipped, stop };
}

function paysThatFit(used) {
  let n = 0;
  const u = { ...used };
  while (fits(u, PAY)) {
    u.c += PAY.c;
    u.t += PAY.t;
    u.s += PAY.s;
    n += 1;
  }
  return n;
}

const cases = [
  ["pays only", [{ tx: PAY, n: 40 }]],
  ["one pay, then cheap, transient 1051", [
    { tx: PAY, n: 1 },
    { tx: CHEAP, n: 400 },
  ]],
  ["one pay, then cheap, transient 0", [
    { tx: PAY, n: 1 },
    { tx: { ...CHEAP, t: 0 }, n: 400 },
  ]],
  ["cheap ranked above the pay, then one pay", [
    { tx: { ...CHEAP, rate: 50000 }, n: 400 },
    { tx: PAY, n: 1 },
  ]],
  ["twenty-six pays, then cheap", [
    { tx: PAY, n: 26 },
    { tx: CHEAP, n: 400 },
  ]],
];

const residuals = [
  ["empty", { c: 0, t: 0, s: 0 }],
  ["hour-18 carrying body leftover compute", { c: 500_000 - 7_236, t: 0, s: 0 }],
  ["tonight full body leftover compute 1432", { c: 500_000 - 1_432, t: 0, s: 0 }],
  ["18:48 log transient already used", { c: 0, t: 323_652, s: 0 }],
];

const out = {
  pay: PAY,
  cheap: CHEAP,
  cases: cases.map(([name, groups]) => ({ name, ...pack(groups) })),
  residuals: residuals.map(([name, used]) => ({ name, pays: paysThatFit(used) })),
  note: {
    secondPayInCarryingBody: paysThatFit({ c: 492_764, t: 0, s: 0 }),
    paysBeforeTransient: paysThatFit({ c: 0, t: 0, s: 0 }),
    computeOnlyCeiling: Math.floor(LIMIT.c / PAY.c),
  },
};

console.log(JSON.stringify(out, null, 2));
