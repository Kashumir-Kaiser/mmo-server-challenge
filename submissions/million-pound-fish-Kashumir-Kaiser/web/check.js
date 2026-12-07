export const sequence = (seed) => [1, 9, 81].map((place) => Math.floor(seed / place) % 9);
export const needle = (seed, elapsed) => (seed + elapsed * 3) % 64;
// Prediction only. The server independently verifies every submitted input log.
export function quality(kind, seed, log, elapsed) {
  const last = log.at(-1)?.[0];
  if (
    last === undefined ||
    last < 3 ||
    last > 120 ||
    last > elapsed + 1 ||
    log.some(([t], i) => i && t <= log[i - 1][0])
  )
    return 0;
  if (kind === 0) {
    const diff = Math.abs(needle(seed, last) - 32);
    return log.length === 1 && log[0][1] === 0 && diff <= 9
      ? 150 - diff * 6
      : 0;
  }
  if (kind !== 1 && kind !== 2) return 0;
  const pattern = sequence(seed);
  return log.length === 3 &&
    log.every(([t, v], i) => v === pattern[i] && t >= (kind === 2 ? 20 : 2))
    ? 150 - Math.floor(Math.min(last, 90) / 2)
    : 0;
}

// Use a separate mix for screen placement so all crew see the same relative
// location, including a member joining a round already in progress.
export function checkPosition(round, seed) {
  let state = (round ^ (seed << 16)) >>> 0;
  const sample = () => {
    state = (state + 0x9e3779b9) >>> 0;
    let m = Math.imul(state ^ (state >>> 16), 0x21f0aaad);
    m = Math.imul(m ^ (m >>> 15), 0x735a2d97);
    return ((m ^ (m >>> 15)) >>> 0) / 4294967296;
  };
  return [sample(), sample()];
}
