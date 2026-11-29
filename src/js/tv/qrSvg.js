// tv/qrSvg.js - Generatore QR Code SVG autonomo (ISO 18004, Versioni 1-4, ECC-L, Byte mode)

const VERSIONS = [
    { v: 1, size: 21, dataCw: 19, ecCw: 7, align: [] },
    { v: 2, size: 25, dataCw: 34, ecCw: 10, align: [6, 18] },
    { v: 3, size: 29, dataCw: 55, ecCw: 15, align: [6, 22] },
    { v: 4, size: 33, dataCw: 80, ecCw: 20, align: [6, 26] },
];

// Tavole log/antilog su campo di Galois GF(256) con polinomio primitivo 0x11D
const GF_EXP = new Uint8Array(512);
const GF_LOG = new Uint8Array(256);
for (let i = 0, x = 1; i < 255; i++) {
    GF_EXP[i] = x; GF_EXP[i + 255] = x; GF_LOG[x] = i;
    x = (x << 1) ^ (x & 0x80 ? 0x11D : 0);
}
const gfMul = (a, b) => (a && b ? GF_EXP[GF_LOG[a] + GF_LOG[b]] : 0);

/** Calcola i byte di correzione errore Reed-Solomon per un blocco dati */
function reedSolomon(data, ecCount) {
    let gen = [1];
    for (let i = 0; i < ecCount; i++) {
        const next = new Array(gen.length + 1).fill(0);
        for (let j = 0; j < gen.length; j++) {
            next[j] ^= gen[j];
            next[j + 1] ^= gfMul(gen[j], GF_EXP[i]);
        }
        gen = next;
    }
    const rem = new Uint8Array(ecCount);
    for (const byte of data) {
        const factor = byte ^ rem[0];
        rem.copyWithin(0, 1);
        rem[ecCount - 1] = 0;
        for (let j = 0; j < ecCount; j++) rem[j] ^= gfMul(gen[j + 1], factor);
    }
    return rem;
}

function buildCodewords(bytes, cfg) {
    const bits = [];
    const pushBits = (val, len) => { for (let i = len - 1; i >= 0; i--) bits.push((val >> i) & 1); };
    pushBits(0b0100, 4); // Modalità Byte
    pushBits(bytes.length, 8);
    for (const b of bytes) pushBits(b, 8);
    const maxBits = cfg.dataCw * 8;
    pushBits(0, Math.min(4, maxBits - bits.length));
    while (bits.length % 8 !== 0) bits.push(0);
    const cw = [];
    for (let i = 0; i < bits.length; i += 8) {
        let v = 0;
        for (let b = 0; b < 8; b++) v = (v << 1) | bits[i + b];
        cw.push(v);
    }
    const pad = [0xEC, 0x11];
    for (let i = 0; cw.length < cfg.dataCw; i++) cw.push(pad[i & 1]);
    return [...cw, ...reedSolomon(cw, cfg.ecCw)];
}

function buildMatrix(text) {
    const bytes = Array.from(new TextEncoder().encode(text));
    const cfg = VERSIONS.find(v => bytes.length <= v.dataCw - 2);
    if (!cfg) return null;
    const N = cfg.size;
    const mat = Array.from({ length: N }, () => new Int8Array(N).fill(-1));
    const fn = Array.from({ length: N }, () => new Uint8Array(N));
    const setFn = (r, c, v) => { if (r >= 0 && c >= 0 && r < N && c < N) { mat[r][c] = v ? 1 : 0; fn[r][c] = 1; } };

    // Finder patterns (3 angoli) + separatori
    for (const [or, oc] of [[0, 0], [0, N - 7], [N - 7, 0]]) {
        for (let r = -1; r <= 7; r++) for (let c = -1; c <= 7; c++) {
            const on = r >= 0 && r <= 6 && c >= 0 && c <= 6 &&
                (r === 0 || r === 6 || c === 0 || c === 6 || (r >= 2 && r <= 4 && c >= 2 && c <= 4));
            setFn(or + r, oc + c, on);
        }
    }
    // Pattern di allineamento (versioni >= 2)
    if (cfg.align.length) {
        const p = cfg.align[1];
        for (let r = -2; r <= 2; r++) for (let c = -2; c <= 2; c++) {
            setFn(p + r, p + c, Math.max(Math.abs(r), Math.abs(c)) !== 1);
        }
    }
    // Timing patterns e modulo scuro fisso
    for (let i = 8; i < N - 8; i++) { setFn(6, i, (i & 1) === 0); setFn(i, 6, (i & 1) === 0); }
    setFn(N - 8, 8, true);

    // Format info ECC-L + Mask 0 (BCH standard 0x77C4)
    const fmt = 0x77C4;
    const fBit = (i) => ((fmt >> (14 - i)) & 1) === 1;
    const c1 = [[8,0],[8,1],[8,2],[8,3],[8,4],[8,5],[8,7],[8,8],[7,8],[5,8],[4,8],[3,8],[2,8],[1,8],[0,8]];
    const c2 = [[N-1,8],[N-2,8],[N-3,8],[N-4,8],[N-5,8],[N-6,8],[N-7,8],[8,N-8],[8,N-7],[8,N-6],[8,N-5],[8,N-4],[8,N-3],[8,N-2],[8,N-1]];
    for (let i = 0; i < 15; i++) { setFn(c1[i][0], c1[i][1], fBit(i)); setFn(c2[i][0], c2[i][1], fBit(i)); }

    // Scrittura dati a zig-zag con Mask 0: (r + c) % 2 === 0
    const allCw = buildCodewords(bytes, cfg);
    let bitIdx = 0;
    for (let col = N - 1; col > 0; col -= 2) {
        if (col === 6) col--;
        const up = (((N - 1 - col) >> 1) & 1) === 0;
        for (let i = 0; i < N; i++) {
            const r = up ? N - 1 - i : i;
            for (const c of [col, col - 1]) {
                if (fn[r][c]) continue;
                const bit = bitIdx < allCw.length * 8 ? (allCw[bitIdx >> 3] >> (7 - (bitIdx & 7))) & 1 : 0;
                bitIdx++;
                mat[r][c] = ((r + c) & 1) === 0 ? (bit ^ 1) : bit;
            }
        }
    }
    return mat;
}

/** Genera una stringa SVG vettoriale nitida del QR Code per un URL LAN */
export function renderQrSvg(text) {
    const mat = buildMatrix(text);
    if (!mat) return '<div style="color:#111;font-size:12px;text-align:center">URL troppo lungo per QR</div>';
    const N = mat.length;
    const q = 4;
    let d = '';
    for (let r = 0; r < N; r++) {
        for (let c = 0; c < N; c++) {
            if (mat[r][c] === 1) d += `M${c + q},${r + q}h1v1h-1z`;
        }
    }
    return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${N + q * 2} ${N + q * 2}" width="100%" height="100%" shape-rendering="crispEdges"><rect width="100%" height="100%" fill="#fff"/><path d="${d}" fill="#000"/></svg>`;
}
