import crypto from "node:crypto";
import tls from "node:tls";

const TRUSTED_CLIENT_TOKEN = "6A5AA1D4EAFF4E9FB37E23D68491D6F4";
const WIN_EPOCH_OFFSET = 11644473600n;
const CHROMIUM_VERSIONS = ["143.0.3650.75", "130.0.2849.68"];

const ALLOWED_VOICES = new Set([
  "en-US-AnaNeural",
  "en-US-JennyNeural",
  "en-US-AriaNeural",
  "en-US-GuyNeural",
  "en-US-AvaMultilingualNeural",
  "en-US-AndrewMultilingualNeural",
  "en-GB-MaisieNeural",
  "en-GB-SoniaNeural",
  "en-GB-RyanNeural",
  "en-GB-LibbyNeural",
  "en-AU-NatashaNeural",
  "en-AU-WilliamNeural",
  "vi-VN-HoaiMyNeural",
  "vi-VN-NamMinhNeural",
]);

function generateSecMsGec(unixSeconds) {
  let ticks = BigInt(Math.floor(unixSeconds)) + WIN_EPOCH_OFFSET;
  ticks -= ticks % 300n;
  const ticks100ns = ticks * 10000000n;
  return crypto
    .createHash("sha256")
    .update(`${ticks100ns.toString()}${TRUSTED_CLIENT_TOKEN}`)
    .digest("hex")
    .toUpperCase();
}

function escapeXml(str) {
  return str
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&apos;");
}

function buildMaskedTextFrame(text) {
  const payload = Buffer.from(text, "utf8");
  const mask = crypto.randomBytes(4);
  const len = payload.length;
  let header;
  if (len < 126) {
    header = Buffer.alloc(6);
    header[0] = 0x81; // FIN + text frame
    header[1] = 0x80 | len;
    mask.copy(header, 2);
  } else if (len < 65536) {
    header = Buffer.alloc(8);
    header[0] = 0x81;
    header[1] = 0x80 | 126;
    header.writeUInt16BE(len, 2);
    mask.copy(header, 4);
  } else {
    throw new Error("Payload too large");
  }
  const masked = Buffer.alloc(len);
  for (let i = 0; i < len; i++) {
    masked[i] = payload[i] ^ mask[i % 4];
  }
  return Buffer.concat([header, masked]);
}

function synthesizeEdgeMp3Once(text, voice, chromiumVersion) {
  return new Promise((resolve, reject) => {
    const connId = crypto.randomBytes(16).toString("hex");
    const muid = crypto.randomBytes(16).toString("hex").toUpperCase();
    const secMsGec = generateSecMsGec(Date.now() / 1000);
    const wsKey = crypto.randomBytes(16).toString("base64");
    const major = chromiumVersion.split(".")[0];
    const path =
      `/consumer/speech/synthesize/readaloud/edge/v1` +
      `?TrustedClientToken=${TRUSTED_CLIENT_TOKEN}` +
      `&Sec-MS-GEC=${secMsGec}` +
      `&Sec-MS-GEC-Version=1-${chromiumVersion}` +
      `&ConnectionId=${connId}`;

    const socket = tls.connect({
      host: "speech.platform.bing.com",
      port: 443,
      servername: "speech.platform.bing.com",
      ALPNProtocols: ["http/1.1"],
    });

    let settled = false;
    let upgraded = false;
    let recvBuf = Buffer.alloc(0);
    const audioChunks = [];

    const finish = (err, data) => {
      if (settled) return;
      settled = true;
      clearTimeout(timer);
      try {
        socket.destroy();
      } catch {
        // ignore
      }
      if (err) reject(err);
      else resolve(data);
    };

    const timer = setTimeout(() => {
      finish(new Error("Edge Neural TTS proxy timeout"));
    }, 9000);

    socket.on("secureConnect", () => {
      const handshake = [
        `GET ${path} HTTP/1.1`,
        "Host: speech.platform.bing.com",
        "Upgrade: websocket",
        "Connection: Upgrade",
        `Sec-WebSocket-Key: ${wsKey}`,
        "Sec-WebSocket-Version: 13",
        "Pragma: no-cache",
        "Cache-Control: no-cache",
        "Origin: chrome-extension://jdiccldimpdaibmpdkjnbmckianbfold",
        `User-Agent: Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/${major}.0.0.0 Safari/537.36 Edg/${major}.0.0.0`,
        `Cookie: muid=${muid};`,
        "",
        "",
      ].join("\r\n");
      socket.write(handshake);
    });

    socket.on("data", (chunk) => {
      recvBuf = Buffer.concat([recvBuf, chunk]);

      if (!upgraded) {
        const headerEnd = recvBuf.indexOf("\r\n\r\n");
        if (headerEnd === -1) return;
        const headerText = recvBuf.subarray(0, headerEnd).toString("utf8");
        if (!headerText.startsWith("HTTP/1.1 101")) {
          finish(new Error(`Edge WS handshake failed: ${headerText.split("\r\n")[0]}`));
          return;
        }
        upgraded = true;
        recvBuf = recvBuf.subarray(headerEnd + 4);

        const configMsg =
          "Content-Type:application/json; charset=utf-8\r\nPath:speech.config\r\n\r\n" +
          '{"context":{"synthesis":{"audio":{"metadataoptions":{"sentenceBoundaryEnabled":"false","wordBoundaryEnabled":"false"},"outputFormat":"audio-24khz-48kbitrate-mono-mp3"}}}}';

        const locale = voice.split("-").slice(0, 2).join("-");
        const reqId = crypto.randomBytes(16).toString("hex");
        const ssml = `<speak version='1.0' xmlns='http://www.w3.org/2001/10/synthesis' xml:lang='${locale}'><voice name='${voice}'><prosody pitch='+0Hz' rate='+0%' volume='+0%'>${escapeXml(text)}</prosody></voice></speak>`;
        const ssmlMsg = `X-RequestId:${reqId}\r\nContent-Type:application/ssml+xml\r\nPath:ssml\r\n\r\n${ssml}`;

        socket.write(buildMaskedTextFrame(configMsg));
        socket.write(buildMaskedTextFrame(ssmlMsg));
      }

      // Parse WebSocket frames
      while (recvBuf.length >= 2) {
        const opcode = recvBuf[0] & 0x0f;
        const masked = (recvBuf[1] & 0x80) !== 0;
        let payloadLen = recvBuf[1] & 0x7f;
        let offset = 2;

        if (payloadLen === 126) {
          if (recvBuf.length < 4) return;
          payloadLen = recvBuf.readUInt16BE(2);
          offset = 4;
        } else if (payloadLen === 127) {
          if (recvBuf.length < 10) return;
          payloadLen = Number(recvBuf.readBigUInt64BE(2));
          offset = 10;
        }

        const maskLen = masked ? 4 : 0;
        const totalLen = offset + maskLen + payloadLen;
        if (recvBuf.length < totalLen) return;

        let payload = recvBuf.subarray(offset + maskLen, totalLen);
        if (masked) {
          const maskKey = recvBuf.subarray(offset, offset + 4);
          const unmasked = Buffer.alloc(payload.length);
          for (let i = 0; i < payload.length; i++) {
            unmasked[i] = payload[i] ^ maskKey[i % 4];
          }
          payload = unmasked;
        }
        recvBuf = recvBuf.subarray(totalLen);

        if (opcode === 0x2 && payload.length > 2) {
          const hLen = payload.readUInt16BE(0);
          const dataStart = 2 + hLen;
          if (dataStart < payload.length) {
            const hStr = payload.subarray(2, dataStart).toString("utf8");
            if (hStr.includes("Path:audio")) {
              audioChunks.push(Buffer.from(payload.subarray(dataStart)));
            }
          }
        } else if (opcode === 0x1) {
          const txt = payload.toString("utf8");
          if (txt.includes("Path:turn.end")) {
            finish(null, Buffer.concat(audioChunks));
            return;
          }
        } else if (opcode === 0x8) {
          finish(null, Buffer.concat(audioChunks));
          return;
        }
      }
    });

    socket.on("error", (err) => finish(err));
    socket.on("end", () => {
      if (audioChunks.length > 0) finish(null, Buffer.concat(audioChunks));
      else finish(new Error("Empty audio stream"));
    });
  });
}

async function synthesizeEdgeMp3(text, voice) {
  let lastErr = new Error("Edge TTS failed");
  for (const ver of CHROMIUM_VERSIONS) {
    try {
      const mp3 = await synthesizeEdgeMp3Once(text, voice, ver);
      if (mp3 && mp3.length > 128) return mp3;
    } catch (err) {
      lastErr = err instanceof Error ? err : new Error(String(err));
    }
  }
  throw lastErr;
}

export default async function handler(req, res) {
  res.setHeader("Access-Control-Allow-Origin", "*");
  res.setHeader("Access-Control-Allow-Methods", "POST, OPTIONS");
  res.setHeader("Access-Control-Allow-Headers", "Content-Type");

  if (req.method === "OPTIONS") {
    return res.status(204).end();
  }
  if (req.method !== "POST") {
    return res.status(405).json({ error: "Method Not Allowed" });
  }

  try {
    const body = typeof req.body === "string" ? JSON.parse(req.body) : req.body || {};
    const rawText = typeof body.text === "string" ? body.text.trim() : "";
    const voice = typeof body.voice === "string" && ALLOWED_VOICES.has(body.voice)
      ? body.voice
      : "en-US-AnaNeural";

    if (!rawText) {
      return res.status(400).json({ error: "Missing text" });
    }
    const text = rawText.slice(0, 450);

    const mp3 = await synthesizeEdgeMp3(text, voice);
    if (!mp3 || mp3.length < 128) {
      return res.status(503).json({ error: "Empty TTS stream" });
    }

    res.setHeader("Cache-Control", "public, max-age=86400, s-maxage=86400");
    return res.status(200).json({
      audioBase64: mp3.toString("base64"),
      mimeType: "audio/mpeg",
      voice,
    });
  } catch (err) {
    return res.status(503).json({
      error: "Native TTS temporarily unavailable, fallback to Web Speech",
      detail: err instanceof Error ? err.message : String(err),
    });
  }
}
