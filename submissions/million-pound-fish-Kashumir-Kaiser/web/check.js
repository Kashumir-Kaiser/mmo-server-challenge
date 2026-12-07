export const sequence = (seed) => [0, 1, 2].map((i) => (seed >> (3 * i)) % 9);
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
