'use strict';

function countersAt(events, index) {
  let diperiksa = 0, diterima = 0, ditolak = 0, totalBobot = 0;
  for (let k = 0; k <= index && k < events.length; k++) {
    const ev = events[k];
    if (ev.type === 'skip') continue;
    diperiksa += 1;
    if (ev.type === 'accept') { diterima += 1; totalBobot += ev.edge.w; }
    else if (ev.type === 'reject') { ditolak += 1; }
  }
  return { diperiksa, diterima, ditolak, totalBobot };
}

module.exports = { countersAt };
