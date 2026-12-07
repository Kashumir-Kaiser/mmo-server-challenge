// Cosmetic family selection, stable across fight phases and landing.
export function fishFamily(weight){
  if(weight===1000000)return 4;
  // Stable visual family only; no species, RNG, or payout changes.
  return (Math.imul(weight|0,0x9e3779b1)>>>29)%4;
}
