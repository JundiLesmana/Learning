'use strict';

function primTableAt(events, index) {
  const ev = events[index];
  const T = ev ? [...ev.T] : [];
  const candidates = ev ? ev.candidates.slice() : [];
  const selected = ev ? ev.selected || ev.edge : null;
  return { T, candidates, selected };
}

module.exports = { primTableAt };
