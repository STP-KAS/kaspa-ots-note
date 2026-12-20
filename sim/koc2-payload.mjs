import crypto from "node:crypto";

export const KOC2_MAGIC = Buffer.from("KOC2", "ascii");
export const KOC2_VERSION = 1;
export const KOC2_HEADER_LEN = 4 + 1 + 1 + 4 + 8 + 32 + 32 + 64; // 146 bytes

export function encodeKoc2Payload(kaspa, { targetBytes, label, privateKey, timestampMs = Date.now() }) {
  if (targetBytes < KOC2_HEADER_LEN + 16) {
    throw new Error(`targetBytes (${targetBytes}) must be >= ${KOC2_HEADER_LEN + 16}`);
  }
  const bodyLen = targetBytes - KOC2_HEADER_LEN;
  const meta = JSON.stringify({
    proto: "KOC2-v230-anchor",
    label,
    targetBytes,
    bodyLen,
    ts: timestampMs,
  });
  const metaBuf = Buffer.from(meta, "utf8");
  const body = Buffer.alloc(bodyLen);
  metaBuf.copy(body, 0, 0, Math.min(metaBuf.length, bodyLen));
  // Deterministic non-zero fill for remaining bytes (verifiable byte-for-byte)
  if (bodyLen > metaBuf.length) {
    let seed = crypto.createHash("sha256").update(meta).digest();
    let off = metaBuf.length;
    while (off < bodyLen) {
      const n = Math.min(seed.length, bodyLen - off);
      seed.copy(body, off, 0, n);
      off += n;
      if (off < bodyLen) seed = crypto.createHash("sha256").update(seed).digest();
    }
  }

  const bodySha256 = crypto.createHash("sha256").update(body).digest();
  const pub = privateKey.toPublicKey();
  const xonlyHex = String(pub.toXOnlyPublicKey()).replace(/^0x/, "").toLowerCase();
  const xonlyBuf = Buffer.from(xonlyHex, "hex");
  if (xonlyBuf.length !== 32) throw new Error("unexpected xonly pubkey len " + xonlyBuf.length);

  // Prefix covered by signature: magic(4) + ver(1) + flags(1) + bodyLen(4) + ts(8) + bodySha256(32) = 50 bytes
  const prefix = Buffer.alloc(50);
  KOC2_MAGIC.copy(prefix, 0);
  prefix.writeUInt8(KOC2_VERSION, 4);
  prefix.writeUInt8(0, 5);
  prefix.writeUInt32BE(bodyLen, 6);
  prefix.writeBigUInt64BE(BigInt(timestampMs), 10);
  bodySha256.copy(prefix, 18);

  const msgToSign = prefix.toString("hex");
  const sigHex = kaspa.signMessage({ message: msgToSign, privateKey });
  const sigBuf = Buffer.from(sigHex, "hex");
  if (sigBuf.length !== 64) throw new Error("unexpected sig len " + sigBuf.length);

  const full = Buffer.concat([prefix, xonlyBuf, sigBuf, body]);
  if (full.length !== targetBytes) throw new Error(`length mismatch ${full.length} != ${targetBytes}`);
  return {
    buffer: full,
    hex: full.toString("hex"),
    sha256: crypto.createHash("sha256").update(full).digest("hex"),
    bodySha256: bodySha256.toString("hex"),
    xonlyHex,
    compressedPubHex: pub.toString(),
  };
}

export function decodeAndVerifyKoc2Payload(kaspa, payloadHexOrBuf, compressedPubHex) {
  const buf = Buffer.isBuffer(payloadHexOrBuf)
    ? payloadHexOrBuf
    : Buffer.from(String(payloadHexOrBuf).replace(/^0x/, ""), "hex");
  if (buf.length < KOC2_HEADER_LEN) return { ok: false, error: "too short: " + buf.length };
  const magic = buf.subarray(0, 4).toString("ascii");
  if (magic !== "KOC2") return { ok: false, error: "bad magic: " + magic };
  const version = buf.readUInt8(4);
  const flags = buf.readUInt8(5);
  const bodyLen = buf.readUInt32BE(6);
  const ts = Number(buf.readBigUInt64BE(10));
  const expectedBodySha = buf.subarray(18, 50).toString("hex");
  const xonlyHex = buf.subarray(50, 82).toString("hex");
  const sigHex = buf.subarray(82, 146).toString("hex");
  const body = buf.subarray(146);
  if (body.length !== bodyLen) return { ok: false, error: `bodyLen mismatch ${body.length} != ${bodyLen}` };
  const actualBodySha = crypto.createHash("sha256").update(body).digest("hex");
  const digestOk = actualBodySha === expectedBodySha;
  const prefixHex = buf.subarray(0, 50).toString("hex");
  // Verify Schnorr signature using kaspa.verifyMessage (takes PublicKey or xonly/compressed)
  let sigOk = false;
  try {
    const pub = new kaspa.PublicKey(compressedPubHex);
    sigOk = Boolean(kaspa.verifyMessage({ message: prefixHex, signature: sigHex, publicKey: pub }));
  } catch (e) {
    return { ok: false, error: "verifyMessage threw: " + e.message };
  }
  return {
    ok: digestOk && sigOk,
    magic,
    version,
    flags,
    totalBytes: buf.length,
    bodyLen,
    ts,
    digestOk,
    sigOk,
    xonlyHex,
    sha256: crypto.createHash("sha256").update(buf).digest("hex"),
  };
}
