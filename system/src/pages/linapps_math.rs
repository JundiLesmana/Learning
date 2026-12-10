//! Pure math functions for Linear Algebra Applications in Computer Science
//! This module contains all the mathematical logic separated from UI

use axum::response::Html;

pub async fn handler() -> Html<String> {
    let body = r#"
<script>
// ============================================================================
// LA MATH - Pure math functions for Linear Algebra Applications
// ============================================================================
var LAMath = (function() {
  'use strict';

  // ============================================================================
  // UTILITIES
  // ============================================================================
  const EPS = 1e-10;

  function gcd(a, b) {
    a = Math.abs(a); b = Math.abs(b);
    while (b) { var t = b; b = a % b; a = t; }
    return a || 1;
  }

  function extendedGcd(a, b) {
    // returns { g, x, y } such that ax + by = g = gcd(a, b)
    if (b === 0) return { g: a, x: 1, y: 0 };
    var res = extendedGcd(b, a % b);
    return { g: res.g, x: res.y, y: res.x - Math.floor(a / b) * res.y };
  }

  function modInverse(a, m) {
    // returns x such that (a * x) % m === 1, or null if no inverse
    var res = extendedGcd(a, m);
    if (res.g !== 1) return null;
    var x = res.x % m;
    return x < 0 ? x + m : x;
  }

  function isInteger(n) {
    return Math.abs(n - Math.round(n)) < EPS;
  }

  function clamp(v, min, max) {
    return Math.max(min, Math.min(max, v));
  }

  function round4(n) { return Math.round(n * 10000) / 10000; }
  function round6(n) { return Math.round(n * 1000000) / 1000000; }

  function formatNumber(n, decimals) {
    if (decimals === undefined) decimals = 4;
    var fixed = n.toFixed(decimals);
    // Remove trailing zeros
    return fixed.replace(/\.?0+$/, '');
  }

  // Seeded random for reproducible results
  function makeSeededRandom(seed) {
    var x = Math.sin(seed) * 10000;
    return function() {
      x = Math.sin(x) * 10000;
      return x - Math.floor(x);
    };
  }

  // ============================================================================
  // FRACTION (exact rational arithmetic)
  // ============================================================================
  function Fraction(n, d) {
    if (d === undefined) d = 1;
    if (!isFinite(n) || !isFinite(d) || d === 0) { this.num = 0; this.den = 1; return; }
    var sign = 1;
    if (n < 0) { sign = -sign; n = -n; }
    if (d < 0) { sign = -sign; d = -d; }
    var g = gcd(n, d);
    this.num = sign * (n / g);
    this.den = d / g;
  }
  Fraction.ZERO = function() { return new Fraction(0, 1); };
  Fraction.ONE = function() { return new Fraction(1, 1); };
  Fraction.prototype.add = function(o) { return new Fraction(this.num * o.den + o.num * this.den, this.den * o.den); };
  Fraction.prototype.sub = function(o) { return new Fraction(this.num * o.den - o.num * this.den, this.den * o.den); };
  Fraction.prototype.mul = function(o) { return new Fraction(this.num * o.num, this.den * o.den); };
  Fraction.prototype.div = function(o) { return new Fraction(this.num * o.den, this.den * o.num); };
  Fraction.prototype.neg = function() { return new Fraction(-this.num, this.den); };
  Fraction.prototype.abs = function() { return new Fraction(Math.abs(this.num), this.den); };
  Fraction.prototype.isZero = function() { return this.num === 0; };
  Fraction.prototype.eq = function(o) { return this.num === o.num && this.den === o.den; };
  Fraction.prototype.toDec = function() { return this.num / this.den; };
  Fraction.prototype.toString = function() { return this.den === 1 ? String(this.num) : this.num + '/' + this.den; };
  Fraction.prototype.toLatex = function() {
    var n = this.num, d = this.den;
    if (d === 1) return n < 0 ? '-' + String(-n) : String(n);
    var nn = n < 0 ? -n : n;
    return (n < 0 ? '-' : '') + '\\frac{' + nn + '}{' + d + '}';
  };

  function parseFraction(s) {
    if (s === null || s === undefined) return null;
    s = String(s).trim().replace(/−/g, '-').replace(/,/g, '.');
    if (s === '') return null;
    var m = /^(-?)(\d+)\/(\d+)$/.exec(s);
    if (m) {
      var n = parseInt(m[2], 10), d = parseInt(m[3], 10);
      if (d === 0) return { error: 'Pembagian nol pada pecahan.' };
      return new Fraction(m[1] === '-' ? -n : n, d);
    }
    m = /^(-?)(\d*\.?\d+)$/.exec(s);
    if (m) {
      var neg = m[1] === '-';
      var parts = m[2].split('.');
      var intPart = parts[0] === '' ? '0' : parts[0];
      var fracPart = parts[1] || '';
      if (fracPart.length > 6) fracPart = fracPart.slice(0, 6);
      var num = parseInt(intPart + fracPart, 10);
      var den = Math.pow(10, fracPart.length);
      return new Fraction(neg ? -num : num, den);
    }
    return null;
  }

  // ============================================================================
  // MATRIX OPERATIONS (Fraction-based for exact arithmetic)
  // ============================================================================
  function matMul(A, B) {
    var n = A.length, m = B[0].length, p = B.length;
    var C = [];
    for (var i = 0; i < n; i++) {
      var row = [];
      for (var j = 0; j < m; j++) {
        var sum = Fraction.ZERO();
        for (var k = 0; k < p; k++) {
          sum = sum.add(A[i][k].mul(B[k][j]));
        }
        row.push(sum);
      }
      C.push(row);
    }
    return C;
  }

  function matMulVec(A, v) {
    var n = A.length;
    var out = [];
    for (var i = 0; i < n; i++) {
      var sum = Fraction.ZERO();
      for (var j = 0; j < n; j++) {
        sum = sum.add(A[i][j].mul(v[j]));
      }
      out.push(sum);
    }
    return out;
  }

  function matTranspose(A) {
    var n = A.length, m = A[0].length;
    var T = [];
    for (var j = 0; j < m; j++) {
      var row = [];
      for (var i = 0; i < n; i++) row.push(A[i][j]);
      T.push(row);
    }
    return T;
  }

  function matIdentity(n) {
    var I = [];
    for (var i = 0; i < n; i++) {
      var row = [];
      for (var j = 0; j < n; j++) row.push(i === j ? Fraction.ONE() : Fraction.ZERO());
      I.push(row);
    }
    return I;
  }

  function matDet(A) {
    var n = A.length;
    var M = A.map(function(row) { return row.slice(); });
    var det = Fraction.ONE();
    for (var col = 0; col < n; col++) {
      var piv = -1;
      for (var r = col; r < n; r++) if (!M[r][col].isZero()) { piv = r; break; }
      if (piv < 0) return Fraction.ZERO();
      if (piv !== col) { var tmp = M[col]; M[col] = M[piv]; M[piv] = tmp; det = det.neg(); }
      det = det.mul(M[col][col]);
      for (var r = col + 1; r < n; r++) {
        if (M[r][col].isZero()) continue;
        var factor = M[r][col].div(M[col][col]);
        for (var c = col; c < n; c++) M[r][c] = M[r][c].sub(factor.mul(M[col][c]));
      }
    }
    return det;
  }

  function matInverse(A) {
    var n = A.length;
    var aug = [];
    for (var i = 0; i < n; i++) {
      var row = A[i].slice();
      for (var j = 0; j < n; j++) row.push(i === j ? Fraction.ONE() : Fraction.ZERO());
      aug.push(row);
    }
    // RREF
    for (var col = 0; col < n; col++) {
      var piv = -1;
      for (var r = col; r < n; r++) if (!aug[r][col].isZero()) { piv = r; break; }
      if (piv < 0) return null; // singular
      if (piv !== col) { var tmp = aug[col]; aug[col] = aug[piv]; aug[piv] = tmp; }
      var inv = Fraction.ONE().div(aug[col][col]);
      for (var c = col; c < 2*n; c++) aug[col][c] = aug[col][c].mul(inv);
      for (var r = 0; r < n; r++) {
        if (r === col) continue;
        if (aug[r][col].isZero()) continue;
        var factor = aug[r][col];
        for (var c = col; c < 2*n; c++) aug[r][c] = aug[r][c].sub(factor.mul(aug[col][c]));
      }
    }
    var inv = [];
    for (var i = 0; i < n; i++) inv.push(aug[i].slice(n));
    return inv;
  }

  function matAdjugate(A) {
    var n = A.length;
    var adj = [];
    for (var i = 0; i < n; i++) {
      var row = [];
      for (var j = 0; j < n; j++) {
        // Cofactor C_ji
        var minor = [];
        for (var r = 0; r < n; r++) if (r !== j) {
          var mrow = [];
          for (var c = 0; c < n; c++) if (c !== i) mrow.push(A[r][c]);
          minor.push(mrow);
        }
        var det = matDet(minor);
        var sign = (i + j) % 2 === 0 ? 1 : -1;
        row.push(new Fraction(sign * det.num, det.den));
      }
      adj.push(row);
    }
    return adj;
  }

  // ============================================================================
  // NUMERIC MATRIX OPERATIONS (for floating-point modules)
  // ============================================================================
  function numMatMul(A, B) {
    var n = A.length, m = B[0].length, p = B.length;
    var C = [];
    for (var i = 0; i < n; i++) {
      var row = [];
      for (var j = 0; j < m; j++) {
        var sum = 0;
        for (var k = 0; k < p; k++) sum += A[i][k] * B[k][j];
        row.push(sum);
      }
      C.push(row);
    }
    return C;
  }

  function numMatMulVec(A, v) {
    var n = A.length;
    var out = [];
    for (var i = 0; i < n; i++) {
      var sum = 0;
      for (var j = 0; j < n; j++) sum += A[i][j] * v[j];
      out.push(sum);
    }
    return out;
  }

  function numMatTranspose(A) {
    var n = A.length, m = A[0].length;
    var T = [];
    for (var j = 0; j < m; j++) {
      var row = [];
      for (var i = 0; i < n; i++) row.push(A[i][j]);
      T.push(row);
    }
    return T;
  }

  function numMatDet(A) {
    var n = A.length;
    var M = A.map(function(row) { return row.slice(); });
    var det = 1;
    for (var col = 0; col < n; col++) {
      var piv = -1;
      for (var r = col; r < n; r++) if (Math.abs(M[r][col]) > EPS) { piv = r; break; }
      if (piv < 0) return 0;
      if (piv !== col) { var tmp = M[col]; M[col] = M[piv]; M[piv] = tmp; det = -det; }
      det *= M[col][col];
      for (var r = col + 1; r < n; r++) {
        if (Math.abs(M[r][col]) < EPS) continue;
        var factor = M[r][col] / M[col][col];
        for (var c = col; c < n; c++) M[r][c] -= factor * M[col][c];
      }
    }
    return det;
  }

  function numMatInverse(A) {
    var n = A.length;
    var aug = [];
    for (var i = 0; i < n; i++) {
      var row = A[i].slice();
      for (var j = 0; j < n; j++) row.push(i === j ? 1 : 0);
      aug.push(row);
    }
    for (var col = 0; col < n; col++) {
      var piv = -1;
      for (var r = col; r < n; r++) if (Math.abs(aug[r][col]) > EPS) { piv = r; break; }
      if (piv < 0) return null;
      if (piv !== col) { var tmp = aug[col]; aug[col] = aug[piv]; aug[piv] = tmp; }
      var inv = 1 / aug[col][col];
      for (var c = col; c < 2*n; c++) aug[col][c] *= inv;
      for (var r = 0; r < n; r++) {
        if (r === col) continue;
        if (Math.abs(aug[r][col]) < EPS) continue;
        var factor = aug[r][col];
        for (var c = col; c < 2*n; c++) aug[r][c] -= factor * aug[col][c];
      }
    }
    var inv = [];
    for (var i = 0; i < n; i++) inv.push(aug[i].slice(n));
    return inv;
  }

  function numVecDot(a, b) {
    var sum = 0;
    for (var i = 0; i < a.length; i++) sum += a[i] * b[i];
    return sum;
  }

  function numVecNorm(v) { return Math.sqrt(numVecDot(v, v)); }

  function numVecNormalize(v) {
    var n = numVecNorm(v);
    return n > EPS ? v.map(function(x) { return x / n; }) : v.map(function() { return 0; });
  }

  // ============================================================================
  // EIGENVALUES/VECTORS (numeric, for 2x2 and small matrices)
  // ============================================================================
  function eigen2x2(A) {
    var a = A[0][0], b = A[0][1], c = A[1][0], d = A[1][1];
    var tr = a + d;
    var det = a*d - b*c;
    var disc = tr*tr - 4*det;
    var eig = [];
    if (disc >= -EPS) {
      var sqrtDisc = disc < 0 ? 0 : Math.sqrt(disc);
      var lam1 = (tr + sqrtDisc) / 2;
      var lam2 = (tr - sqrtDisc) / 2;
      function eigenvec(lam) {
        var m00 = a - lam, m01 = b, m10 = c, m11 = d - lam;
        if (Math.abs(m00) > Math.abs(m10)) {
          if (Math.abs(m00) > EPS) return numVecNormalize([-m01/m00, 1]);
          if (Math.abs(m01) > EPS) return numVecNormalize([1, -m00/m01]);
        } else {
          if (Math.abs(m10) > EPS) return numVecNormalize([-m11/m10, 1]);
          if (Math.abs(m11) > EPS) return numVecNormalize([1, -m10/m11]);
        }
        return [1, 0];
      }
      var v1 = eigenvec(lam1);
      var v2 = eigenvec(lam2);
      var cross = Math.abs(v1[0]*v2[1] - v1[1]*v2[0]);
      if (Math.abs(lam1 - lam2) < EPS && cross < EPS) {
        if (Math.abs(a - lam1) < EPS && Math.abs(d - lam1) < EPS && Math.abs(b) < EPS && Math.abs(c) < EPS) {
          eig.push({ lambda: lam1, vec: v1, fullSpace: true, multiplicity: 2 });
        } else {
          eig.push({ lambda: lam1, vec: v1, fullSpace: false, multiplicity: 2 });
        }
      } else {
        eig.push({ lambda: lam1, vec: v1, fullSpace: false, multiplicity: 1 });
        if (Math.abs(lam1 - lam2) > EPS) eig.push({ lambda: lam2, vec: v2, fullSpace: false, multiplicity: 1 });
      }
    } else {
      var re = tr / 2;
      var im = Math.sqrt(-disc) / 2;
      eig.push({ lambda: re + im, lambdaRe: re, lambdaIm: im, complex: true });
      eig.push({ lambda: re - im, lambdaRe: re, lambdaIm: -im, complex: true });
    }
    return eig;
  }

  // Power iteration for dominant eigenvector
  function powerIteration(M, d, tol, maxIter) {
    var n = M.length;
    var r = new Array(n).fill(1/n);
    var history = [];
    for (var iter = 0; iter < maxIter; iter++) {
      var oldR = r.slice();
      // r <- d * M * r + (1-d)/n
      var Mr = numMatMulVec(M, r);
      r = Mr.map(function(x) { return d * x + (1-d)/n; });
      // L1 norm
      var sum = r.reduce(function(a,b) { return a+b; }, 0);
      r = r.map(function(x) { return x / sum; });
      // L1 difference
      var diff = 0;
      for (var i = 0; i < n; i++) diff += Math.abs(r[i] - oldR[i]);
      history.push({ iter: iter, r: r.slice(), diff: diff });
      if (diff < tol) break;
    }
    return { r: r, history: history, iterations: history.length };
  }

  // ============================================================================
  // MODULE A: GRAPHICS (2D Transformations with Homogeneous Coordinates)
  // ============================================================================
  function makeTranslation(tx, ty) {
    return [
      [1, 0, tx],
      [0, 1, ty],
      [0, 0, 1]
    ];
  }

  function makeRotation(deg) {
    var rad = deg * Math.PI / 180;
    var c = Math.cos(rad), s = Math.sin(rad);
    return [
      [c, -s, 0],
      [s,  c, 0],
      [0,  0, 1]
    ];
  }

  function makeScale(sx, sy) {
    return [
      [sx, 0,  0],
      [0,  sy, 0],
      [0,  0,  1]
    ];
  }

  function makeShear(kx, ky) {
    return [
      [1, kx, 0],
      [ky, 1, 0],
      [0,  0, 1]
    ];
  }

  function makeReflection(type) {
    // type: 'x', 'y', 'y=x'
    if (type === 'x') return [[1, 0, 0], [0, -1, 0], [0, 0, 1]];
    if (type === 'y') return [[-1, 0, 0], [0, 1, 0], [0, 0, 1]];
    if (type === 'y=x') return [[0, 1, 0], [1, 0, 0], [0, 0, 1]];
    return [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
  }

  function mat3Mul(A, B) {
    var C = [[0,0,0],[0,0,0],[0,0,0]];
    for (var i = 0; i < 3; i++)
      for (var j = 0; j < 3; j++)
        for (var k = 0; k < 3; k++)
          C[i][j] += A[i][k] * B[k][j];
    return C;
  }

  function mat3MulVec(M, v) {
    // v = [x, y, 1]
    return [
      M[0][0]*v[0] + M[0][1]*v[1] + M[0][2]*v[2],
      M[1][0]*v[0] + M[1][1]*v[1] + M[1][2]*v[2],
      M[2][0]*v[0] + M[2][1]*v[1] + M[2][2]*v[2]
    ];
  }

  function mat3Det2x2(M) { return M[0][0]*M[1][1] - M[0][1]*M[1][0]; }

  function mat3Inverse(M) {
    // Only for affine transforms (last row [0,0,1])
    var a = M[0][0], b = M[0][1], c = M[0][2];
    var d = M[1][0], e = M[1][1], f = M[1][2];
    var det = a*e - b*d;
    if (Math.abs(det) < EPS) return null;
    var invDet = 1/det;
    return [
      [ e*invDet, -b*invDet, (b*f - e*c)*invDet ],
      [-d*invDet,  a*invDet, (d*c - a*f)*invDet ],
      [ 0, 0, 1 ]
    ];
  }

  function applyTransforms(points, transforms, combine) {
    // points: array of [x, y]
    // transforms: array of 3x3 matrices
    // combine: true = multiply all first, false = apply sequentially
    var results = [];
    if (combine) {
      var M = [[1,0,0],[0,1,0],[0,0,1]];
      // Note: transforms applied in order T1, T2, ... means M = Tn * ... * T2 * T1
      for (var i = transforms.length - 1; i >= 0; i--) {
        M = mat3Mul(transforms[i], M);
      }
      for (var i = 0; i < points.length; i++) {
        var v = [points[i][0], points[i][1], 1];
        var v2 = mat3MulVec(M, v);
        results.push({ original: points[i], transformed: [v2[0], v2[1]], M: M });
      }
      return { points: results, combinedMatrix: M };
    } else {
      var M = [[1,0,0],[0,1,0],[0,0,1]];
      var intermediate = points.map(function(p) { return [p[0], p[1]]; });
      var steps = [];
      for (var t = 0; t < transforms.length; t++) {
        var next = [];
        for (var i = 0; i < intermediate.length; i++) {
          var v = [intermediate[i][0], intermediate[i][1], 1];
          var v2 = mat3MulVec(transforms[t], v);
          next.push([v2[0], v2[1]]);
        }
        steps.push({ matrix: transforms[t], points: next.map(function(p) { return p.slice(); }) });
        intermediate = next;
      }
      for (var i = 0; i < points.length; i++) {
        var path = [points[i]];
        for (var s = 0; s < steps.length; s++) path.push(steps[s].points[i]);
        results.push({ original: points[i], path: path, final: intermediate[i] });
      }
      return { points: results, steps: steps };
    }
  }

  function polygonArea(points) {
    // Shoelace formula
    var n = points.length;
    var area = 0;
    for (var i = 0; i < n; i++) {
      var j = (i + 1) % n;
      area += points[i][0] * points[j][1] - points[j][0] * points[i][1];
    }
    return Math.abs(area) / 2;
  }

  // ============================================================================
  // MODULE B: IMAGE PROCESSING (Convolution)
  // ============================================================================
  function getKernel(name) {
    var kernels = {
      'box3': { k: [[1,1,1],[1,1,1],[1,1,1]], div: 9, label: 'Box Blur 3×3' },
      'gaussian3': { k: [[1,2,1],[2,4,2],[1,2,1]], div: 16, label: 'Gaussian 3×3' },
      'sharpen': { k: [[0,-1,0],[-1,5,-1],[0,-1,0]], div: 1, label: 'Sharpen' },
      'sobelX': { k: [[-1,0,1],[-2,0,2],[-1,0,1]], div: 1, label: 'Sobel X' },
      'sobelY': { k: [[-1,-2,-1],[0,0,0],[1,2,1]], div: 1, label: 'Sobel Y' },
      'laplacian': { k: [[0,1,0],[1,-4,1],[0,1,0]], div: 1, label: 'Laplacian' },
      'identity': { k: [[0,0,0],[0,1,0],[0,0,0]], div: 1, label: 'Identitas' }
    };
    return kernels[name] || kernels['identity'];
  }

  function convolve(image, kernel, normalize, padding) {
    // image: 2D array of numbers
    // kernel: 2D array (odd dimensions)
    // padding: 'zero' or 'replicate'
    var h = image.length, w = image[0].length;
    var kh = kernel.length, kw = kernel[0].length;
    var kh2 = Math.floor(kh/2), kw2 = Math.floor(kw/2);
    var result = [];
    for (var y = 0; y < h; y++) {
      var row = [];
      for (var x = 0; x < w; x++) {
        var sum = 0;
        for (var ky = 0; ky < kh; ky++) {
          for (var kx = 0; kx < kw; kx++) {
            var iy = y + ky - kh2;
            var ix = x + kx - kw2;
            var val;
            if (iy >= 0 && iy < h && ix >= 0 && ix < w) {
              val = image[iy][ix];
            } else if (padding === 'replicate') {
              var cy = Math.max(0, Math.min(h-1, iy));
              var cx = Math.max(0, Math.min(w-1, ix));
              val = image[cy][cx];
            } else {
              val = 0; // zero padding
            }
            sum += val * kernel[ky][kx];
          }
        }
        if (normalize) sum /= (kh * kw); // or sum of kernel weights
        row.push(sum);
      }
      result.push(row);
    }
    return result;
  }

  function convolveWithDetail(image, kernel, padding) {
    // Returns result and detail for a specific pixel
    var h = image.length, w = image[0].length;
    var kh = kernel.length, kw = kernel[0].length;
    var kh2 = Math.floor(kh/2), kw2 = Math.floor(kw/2);
    var result = [];
    for (var y = 0; y < h; y++) {
      var row = [];
      for (var x = 0; x < w; x++) {
        var sum = 0;
        var terms = [];
        for (var ky = 0; ky < kh; ky++) {
          for (var kx = 0; kx < kw; kx++) {
            var iy = y + ky - kh2;
            var ix = x + kx - kw2;
            var val;
            if (iy >= 0 && iy < h && ix >= 0 && ix < w) {
              val = image[iy][ix];
            } else if (padding === 'replicate') {
              var cy = Math.max(0, Math.min(h-1, iy));
              var cx = Math.max(0, Math.min(w-1, ix));
              val = image[cy][cx];
            } else {
              val = 0;
            }
            var term = val * kernel[ky][kx];
            sum += term;
            terms.push({ ky: ky, kx: kx, imgVal: val, kerVal: kernel[ky][kx], product: term });
          }
        }
        row.push({ value: sum, terms: terms });
      }
      result.push(row);
    }
    return result;
  }

  // Convolution as large matrix multiplication (for small images)
  function convolutionAsMatrix(image, kernel) {
    var h = image.length, w = image[0].length;
    var n = h * w;
    var kh = kernel.length, kw = kernel[0].length;
    var kh2 = Math.floor(kh/2), kw2 = Math.floor(kw/2);
    var M = [];
    for (var i = 0; i < n; i++) {
      var row = new Array(n).fill(0);
      var y = Math.floor(i / w), x = i % w;
      for (var ky = 0; ky < kh; ky++) {
        for (var kx = 0; kx < kw; kx++) {
          var iy = y + ky - kh2, ix = x + kx - kw2;
          if (iy >= 0 && iy < h && ix >= 0 && ix < w) {
            var j = iy * w + ix;
            row[j] = kernel[ky][kx];
          }
        }
      }
      M.push(row);
    }
    return M;
  }

  // ============================================================================
  // MODULE C: PAGERANK
  // ============================================================================
  function buildTransitionMatrix(n, links) {
    // links: array of { from: j, to: i } (0-indexed)
    // M[i][j] = 1/outdegree(j) if j links to i
    var M = [];
    for (var i = 0; i < n; i++) {
      var row = new Array(n).fill(0);
      M.push(row);
    }
    var outdeg = new Array(n).fill(0);
    for (var k = 0; k < links.length; k++) outdeg[links[k].from]++;
    for (var k = 0; k < links.length; k++) {
      var j = links[k].from, i = links[k].to;
      if (outdeg[j] > 0) M[i][j] += 1 / outdeg[j];
    }
    // Handle dangling nodes (outdeg = 0): distribute evenly
    for (var j = 0; j < n; j++) {
      if (outdeg[j] === 0) {
        for (var i = 0; i < n; i++) M[i][j] += 1 / n;
      }
    }
    return M;
  }

  function pageRank(n, links, d, tol, maxIter) {
    var M = buildTransitionMatrix(n, links);
    return powerIteration(M, d, tol, maxIter);
  }

  // ============================================================================
  // MODULE D1: LINEAR REGRESSION (Least Squares)
  // ============================================================================
  function linearRegression(points, degree) {
    // points: array of { x, y }
    // degree: 1, 2, or 3
    var n = points.length;
    var m = degree + 1; // number of coefficients
    // Build design matrix X (n x m)
    var X = [];
    var y = [];
    for (var i = 0; i < n; i++) {
      var row = [];
      for (var j = 0; j <= degree; j++) row.push(Math.pow(points[i].x, j));
      X.push(row);
      y.push(points[i].y);
    }
    // X^T X
    var XT = numMatTranspose(X);
    var XTX = numMatMul(XT, X);
    // X^T y
    var XTy = [];
    for (var j = 0; j < m; j++) {
      var sum = 0;
      for (var i = 0; i < n; i++) sum += XT[j][i] * y[i];
      XTy.push(sum);
    }
    // (X^T X)^-1
    var XTXInv = numMatInverse(XTX);
    if (!XTXInv) return { error: 'XᵀX singular (kolinearitas sempurna)', XTX: XTX, XTy: XTy };
    // beta = (X^T X)^-1 X^T y
    var beta = [];
    for (var i = 0; i < m; i++) {
      var sum = 0;
      for (var j = 0; j < m; j++) sum += XTXInv[i][j] * XTy[j];
      beta.push(sum);
    }
    // Predictions
    var yPred = [];
    for (var i = 0; i < n; i++) {
      var pred = 0;
      for (var j = 0; j < m; j++) pred += beta[j] * Math.pow(points[i].x, j);
      yPred.push(pred);
    }
    // Residuals
    var residuals = [];
    var SSE = 0;
    for (var i = 0; i < n; i++) {
      var res = y[i] - yPred[i];
      residuals.push(res);
      SSE += res * res;
    }
    // R²
    var yMean = y.reduce(function(a,b) { return a+b; }, 0) / n;
    var SST = 0;
    for (var i = 0; i < n; i++) SST += Math.pow(y[i] - yMean, 2);
    var R2 = SST > 0 ? 1 - SSE/SST : 1;
    return { beta: beta, X: X, XTX: XTX, XTy: XTy, yPred: yPred, residuals: residuals, SSE: SSE, R2: R2 };
  }

  // ============================================================================
  // MODULE D2: PCA
  // ============================================================================
  function pca(points) {
    // points: array of [x, y] or [x, y, z]
    var n = points.length;
    var d = points[0].length;
    // Center data
    var mean = new Array(d).fill(0);
    for (var i = 0; i < n; i++) for (var j = 0; j < d; j++) mean[j] += points[i][j];
    for (var j = 0; j < d; j++) mean[j] /= n;
    var centered = points.map(function(p) { return p.map(function(v, j) { return v - mean[j]; }); });
    // Covariance matrix (d x d)
    var cov = [];
    for (var i = 0; i < d; i++) {
      var row = new Array(d).fill(0);
      cov.push(row);
    }
    for (var k = 0; k < n; k++) {
      for (var i = 0; i < d; i++) {
        for (var j = 0; j < d; j++) {
          cov[i][j] += centered[k][i] * centered[k][j];
        }
      }
    }
    for (var i = 0; i < d; i++) for (var j = 0; j < d; j++) cov[i][j] /= (n - 1);
    // Eigen decomposition of cov
    var eig = (d === 2) ? eigen2x2(cov) : eigenGeneral(cov);
    // Sort by eigenvalue descending
    eig.sort(function(a,b) { return b.lambda - a.lambda; });
    // Eigenvectors as columns
    var V = [];
    for (var j = 0; j < d; j++) {
      var col = [];
      for (var i = 0; i < d; i++) col.push(eig[j].vec[i]);
      V.push(col);
    }
    V = numMatTranspose(V); // now V[i][j] = i-th eigenvector, j-th component
    // Explained variance
    var totalVar = eig.reduce(function(a,b) { return a + b.lambda; }, 0);
    var explained = eig.map(function(e) { return e.lambda / totalVar; });
    // Project data
    var projected = centered.map(function(p) { return numMatMulVec(V, p); });
    // Reconstruction with k components
    function reconstruct(k) {
      var recon = [];
      for (var i = 0; i < n; i++) {
        var p = new Array(d).fill(0);
        for (var j = 0; j < Math.min(k, d); j++) {
          for (var c = 0; c < d; c++) {
            p[c] += projected[i][j] * V[c][j];
          }
        }
        for (var c = 0; c < d; c++) p[c] += mean[c];
        recon.push(p);
      }
      return recon;
    }
    function reconError(k) {
      var rec = reconstruct(k);
      var err = 0;
      for (var i = 0; i < n; i++) for (var c = 0; c < d; c++) {
        var diff = points[i][c] - rec[i][c];
        err += diff * diff;
      }
      return err;
    }
    return { mean: mean, centered: centered, cov: cov, eig: eig, V: V, projected: projected, explained: explained, reconstruct: reconstruct, reconError: reconError };
  }

  // General eigen for small matrices (using power iteration + deflation)
  function eigenGeneral(A) {
    var n = A.length;
    var eig = [];
    var B = A.map(function(row) { return row.slice(); });
    for (var k = 0; k < n; k++) {
      // Power iteration on B
      var v = new Array(n).fill(1/Math.sqrt(n));
      for (var iter = 0; iter < 100; iter++) {
        var Bv = numMatMulVec(B, v);
        var norm = numVecNorm(Bv);
        if (norm < EPS) break;
        var vNew = Bv.map(function(x) { return x / norm; });
        var diff = 0;
        for (var i = 0; i < n; i++) diff += Math.abs(vNew[i] - v[i]);
        v = vNew;
        if (diff < 1e-10) break;
      }
      var lambda = numVecDot(v, numMatMulVec(B, v));
      eig.push({ lambda: lambda, vec: v });
      // Deflation: B <- B - lambda * v * v^T
      for (var i = 0; i < n; i++) for (var j = 0; j < n; j++) B[i][j] -= lambda * v[i] * v[j];
    }
    return eig;
  }

  // ============================================================================
  // MODULE D3: SVD (via eigen of A^T A)
  // ============================================================================
  function svd(A) {
    var m = A.length, n = A[0].length;
    var AT = numMatTranspose(A);
    var ATA = numMatMul(AT, A);
    var eig = eigenGeneral(ATA);
    eig.sort(function(a,b) { return b.lambda - a.lambda; });
    var V = [];
    var singular = [];
    for (var i = 0; i < eig.length; i++) {
      if (eig[i].lambda > EPS) {
        singular.push(Math.sqrt(eig[i].lambda));
        V.push(eig[i].vec);
      } else {
        singular.push(0);
        V.push(eig[i].vec);
      }
    }
    V = numMatTranspose(V);
    // U = A * V * Sigma^-1
    var U = [];
    for (var i = 0; i < m; i++) {
      var row = [];
      for (var j = 0; j < singular.length; j++) {
        var sum = 0;
        for (var k = 0; k < n; k++) sum += A[i][k] * V[k][j];
        row.push(singular[j] > EPS ? sum / singular[j] : 0);
      }
      U.push(row);
    }
    return { U: U, singular: singular, V: V };
  }

  function svdApprox(A, k) {
    var svdResult = svd(A);
    var U = svdResult.U, s = svdResult.singular, V = svdResult.V;
    var m = A.length, n = A[0].length;
    var approx = [];
    for (var i = 0; i < m; i++) {
      var row = new Array(n).fill(0);
      for (var j = 0; j < Math.min(k, s.length); j++) {
        for (var c = 0; c < n; c++) row[c] += s[j] * U[i][j] * V[c][j];
      }
      approx.push(row);
    }
    // Frobenius error
    var err = 0;
    for (var i = 0; i < m; i++) for (var j = 0; j < n; j++) {
      var diff = A[i][j] - approx[i][j];
      err += diff * diff;
    }
    err = Math.sqrt(err);
    return { approx: approx, error: err, rank: k };
  }

  // ============================================================================
  // MODULE E: HILL CIPHER (mod 26)
  // ============================================================================
  function textToNumbers(text) {
    return text.toUpperCase().replace(/[^A-Z]/g, '').split('').map(function(c) { return c.charCodeAt(0) - 65; });
  }

  function numbersToText(nums) {
    return nums.map(function(n) { return String.fromCharCode((n % 26 + 26) % 26 + 65); }).join('');
  }

  function hillEncrypt(plaintext, K, blockSize) {
    var nums = textToNumbers(plaintext);
    var padding = (blockSize - nums.length % blockSize) % blockSize;
    for (var i = 0; i < padding; i++) nums.push(23); // X = 23
    var ciphertext = [];
    var blocks = [];
    for (var i = 0; i < nums.length; i += blockSize) {
      var block = nums.slice(i, i + blockSize);
      var cblock = [];
      for (var r = 0; r < blockSize; r++) {
        var sum = 0;
        for (var c = 0; c < blockSize; c++) sum += K[r][c] * block[c];
        cblock.push(sum % 26);
      }
      blocks.push({ plain: block.slice(), cipher: cblock.slice() });
      ciphertext.push.apply(ciphertext, cblock);
    }
    return { ciphertext: numbersToText(ciphertext), blocks: blocks, padding: padding };
  }

  function hillDecrypt(ciphertext, K, blockSize) {
    var nums = textToNumbers(ciphertext);
    // Need K inverse mod 26
    var KInv = matInverseMod26(K);
    if (!KInv) return { error: 'Kunci tidak memiliki invers modulo 26' };
    var plaintext = [];
    var blocks = [];
    for (var i = 0; i < nums.length; i += blockSize) {
      var block = nums.slice(i, i + blockSize);
      var pblock = [];
      for (var r = 0; r < blockSize; r++) {
        var sum = 0;
        for (var c = 0; c < blockSize; c++) sum += KInv[r][c] * block[c];
        pblock.push(((sum % 26) + 26) % 26);
      }
      blocks.push({ cipher: block.slice(), plain: pblock.slice() });
      plaintext.push.apply(plaintext, pblock);
    }
    return { plaintext: numbersToText(plaintext), blocks: blocks };
  }

  function matInverseMod26(K) {
    var n = K.length;
    // Convert to Fraction for exact determinant
    var KFrac = K.map(function(row) { return row.map(function(x) { return new Fraction(x, 1); }); });
    var det = matDet(KFrac);
    var detMod = ((det.num % det.den) * modInverse(det.den, 26)) % 26;
    if (detMod < 0) detMod += 26;
    if (gcd(detMod, 26) !== 1) return null;
    var detInv = modInverse(detMod, 26);
    // Adjugate mod 26
    var adj = matAdjugate(KFrac);
    var KInv = [];
    for (var i = 0; i < n; i++) {
      var row = [];
      for (var j = 0; j < n; j++) {
        var val = adj[i][j].num * detInv;
        row.push(((val % 26) + 26) % 26);
      }
      KInv.push(row);
    }
    return KInv;
  }

  function validateHillKey(K) {
    var n = K.length;
    var KFrac = K.map(function(row) { return row.map(function(x) { return new Fraction(x, 1); }); });
    var det = matDet(KFrac);
    var detMod = ((det.num % det.den) * modInverse(det.den, 26)) % 26;
    if (detMod < 0) detMod += 26;
    var g = gcd(detMod, 26);
    var detInv = g === 1 ? modInverse(detMod, 26) : null;
    var KInv = g === 1 ? matInverseMod26(K) : null;
    // Check K * KInv ≡ I
    var check = KInv ? true : false;
    if (check) {
      var prod = [];
      for (var i = 0; i < n; i++) {
        var row = [];
        for (var j = 0; j < n; j++) {
          var sum = 0;
          for (var k = 0; k < n; k++) sum += K[i][k] * KInv[k][j];
          row.push(sum % 26);
        }
        prod.push(row);
      }
      check = true;
      for (var i = 0; i < n; i++) for (var j = 0; j < n; j++) {
        if ((i === j && prod[i][j] !== 1) || (i !== j && prod[i][j] !== 0)) check = false;
      }
    }
    return { det: det.toDec(), detMod: detMod, gcd: g, detInv: detInv, KInv: KInv, valid: g === 1, check: check };
  }

  function generateRandomHillKey(blockSize, seed) {
    var rng = makeSeededRandom(seed || Date.now());
    var attempts = 0;
    while (attempts < 1000) {
      var K = [];
      for (var i = 0; i < blockSize; i++) {
        var row = [];
        for (var j = 0; j < blockSize; j++) row.push(Math.floor(rng() * 26));
        K.push(row);
      }
      var val = validateHillKey(K);
      if (val.valid) return { K: K, validation: val };
      attempts++;
    }
    return null;
  }

  function knownPlaintextAttack(plainBlocks, cipherBlocks) {
    // plainBlocks: 2x2 matrix of plaintext numbers (columns are blocks)
    // cipherBlocks: 2x2 matrix of ciphertext numbers
    // K * P = C mod 26 => K = C * P^-1 mod 26
    var n = plainBlocks.length;
    var P = plainBlocks.map(function(row) { return row.map(function(x) { return new Fraction(x, 1); }); });
    var C = cipherBlocks.map(function(row) { return row.map(function(x) { return new Fraction(x, 1); }); });
    var PInv = matInverse(P);
    if (!PInv) return { error: 'Matriks plaintext tidak invertibel modulo 26' };
    // Convert PInv to mod 26
    var PInvMod = [];
    for (var i = 0; i < n; i++) {
      var row = [];
      for (var j = 0; j < n; j++) {
        var f = PInv[i][j];
        var val = (f.num * modInverse(f.den, 26)) % 26;
        row.push(((val % 26) + 26) % 26);
      }
      PInvMod.push(row);
    }
    // K = C * PInvMod mod 26
    var K = [];
    for (var i = 0; i < n; i++) {
      var row = [];
      for (var j = 0; j < n; j++) {
        var sum = 0;
        for (var k = 0; k < n; k++) sum += C[i][k].num * PInvMod[k][j];
        row.push(((sum % 26) + 26) % 26);
      }
      K.push(row);
    }
    return { K: K };
  }

  // ============================================================================
  // MODULE F: COSINE SIMILARITY
  // ============================================================================
  function cosineSimilarity(a, b) {
    var dot = 0, na = 0, nb = 0;
    for (var i = 0; i < a.length; i++) {
      dot += a[i] * b[i];
      na += a[i] * a[i];
      nb += b[i] * b[i];
    }
    na = Math.sqrt(na); nb = Math.sqrt(nb);
    if (na < EPS || nb < EPS) return { similarity: null, angle: null, dot: dot, normA: na, normB: nb, error: 'Vektor nol: kemiripan tidak terdefinisi' };
    var sim = dot / (na * nb);
    var angle = Math.acos(clamp(sim, -1, 1)) * 180 / Math.PI;
    return { similarity: sim, angle: angle, dot: dot, normA: na, normB: nb };
  }

  function tfidfMatrix(documents, stopwords) {
    // documents: array of strings
    // stopwords: set of words to ignore
    var vocab = {};
    var docTerms = [];
    for (var d = 0; d < documents.length; d++) {
      var words = documents[d].toLowerCase().match(/[a-z]+/g) || [];
      var freq = {};
      for (var w = 0; w < words.length; w++) {
        if (stopwords && stopwords[words[w]]) continue;
        freq[words[w]] = (freq[words[w]] || 0) + 1;
        vocab[words[w]] = true;
      }
      docTerms.push(freq);
    }
    var terms = Object.keys(vocab).sort();
    var N = documents.length;
    // IDF
    var idf = {};
    for (var t = 0; t < terms.length; t++) {
      var df = 0;
      for (var d = 0; d < N; d++) if (docTerms[d][terms[t]]) df++;
      idf[terms[t]] = Math.log(N / df);
    }
    // TF-IDF matrix (terms x docs)
    var M = [];
    for (var t = 0; t < terms.length; t++) {
      var row = [];
      for (var d = 0; d < N; d++) {
        var tf = docTerms[d][terms[t]] || 0;
        row.push(tf * idf[terms[t]]);
      }
      M.push(row);
    }
    return { matrix: M, terms: terms, idf: idf, docTerms: docTerms };
  }

  function buildQueryVector(query, terms, idf, stopwords) {
    var words = query.toLowerCase().match(/[a-z]+/g) || [];
    var freq = {};
    for (var w = 0; w < words.length; w++) {
      if (stopwords && stopwords[words[w]]) continue;
      freq[words[w]] = (freq[words[w]] || 0) + 1;
    }
    var vec = [];
    for (var t = 0; t < terms.length; t++) {
      var tf = freq[terms[t]] || 0;
      vec.push(tf * (idf[terms[t]] || 0));
    }
    return vec;
  }

  function predictRating(userItemMatrix, userIdx, itemIdx, similarities) {
    // userItemMatrix: users x items
    // similarities: user x user matrix
    // Predict rating for userIdx, itemIdx using weighted average of similar users
    var nUsers = userItemMatrix.length;
    var num = 0, den = 0;
    for (var u = 0; u < nUsers; u++) {
      if (u === userIdx) continue;
      var sim = similarities[userIdx][u];
      var rating = userItemMatrix[u][itemIdx];
      if (rating > 0 && sim > 0) {
        num += sim * rating;
        den += sim;
      }
    }
    return den > 0 ? num / den : 0;
  }

  // ============================================================================
  // MODULE G: GRAPH & ADJACENCY MATRIX
  // ============================================================================
  function buildAdjacencyMatrix(n, edges) {
    // edges: array of [u, v] (0-indexed, undirected)
    var A = [];
    for (var i = 0; i < n; i++) { var row = new Array(n).fill(0); A.push(row); }
    for (var k = 0; k < edges.length; k++) {
      var u = edges[k][0], v = edges[k][1];
      A[u][v] = 1; A[v][u] = 1;
    }
    return A;
  }

  function matPower(A, k) {
    var n = A.length;
    var result = matIdentity(n).map(function(row) { return row.map(function(x) { return new Fraction(x.num, x.den); }); });
    var base = A.map(function(row) { return row.map(function(x) { return new Fraction(x, 1); }); });
    while (k > 0) {
      if (k % 2 === 1) result = matMul(result, base);
      base = matMul(base, base);
      k = Math.floor(k / 2);
    }
    return result;
  }

  function countTriangles(A) {
    // trace(A^3) / 6
    var A3 = matPower(A, 3);
    var trace = 0;
    for (var i = 0; i < A3.length; i++) trace += A3[i][i].toDec();
    return trace / 6;
  }

  function isConnected(A) {
    var n = A.length;
    // Check if I + A + A^2 + ... + A^(n-1) has no zero entries
    var sum = matIdentity(n).map(function(row) { return row.map(function(x) { return new Fraction(x.num, x.den); }); });
    var power = A.map(function(row) { return row.map(function(x) { return new Fraction(x, 1); }); });
    for (var k = 1; k < n; k++) {
      for (var i = 0; i < n; i++) for (var j = 0; j < n; j++) sum[i][j] = sum[i][j].add(power[i][j]);
      power = matMul(power, A.map(function(row) { return row.map(function(x) { return new Fraction(x, 1); }); }));
    }
    for (var i = 0; i < n; i++) for (var j = 0; j < n; j++) if (sum[i][j].isZero()) return false;
    return true;
  }

  // ============================================================================
  // EXPORT
  // ============================================================================
  return {
    // Utilities
    EPS: EPS, gcd: gcd, extendedGcd: extendedGcd, modInverse: modInverse,
    makeSeededRandom: makeSeededRandom, clamp: clamp, formatNumber: formatNumber,
    // Fraction
    Fraction: Fraction, parseFraction: parseFraction,
    // Matrix (Fraction)
    matMul: matMul, matMulVec: matMulVec, matTranspose: matTranspose,
    matIdentity: matIdentity, matDet: matDet, matInverse: matInverse, matAdjugate: matAdjugate,
    // Matrix (Numeric)
    numMatMul: numMatMul, numMatMulVec: numMatMulVec, numMatTranspose: numMatTranspose,
    numMatDet: numMatDet, numMatInverse: numMatInverse, numVecDot: numVecDot,
    numVecNorm: numVecNorm, numVecNormalize: numVecNormalize,
    // Eigen
    eigen2x2: eigen2x2, eigenGeneral: eigenGeneral, powerIteration: powerIteration,
    // Module A: Graphics
    makeTranslation: makeTranslation, makeRotation: makeRotation, makeScale: makeScale,
    makeShear: makeShear, makeReflection: makeReflection, mat3Mul: mat3Mul,
    mat3MulVec: mat3MulVec, mat3Det2x2: mat3Det2x2, mat3Inverse: mat3Inverse,
    applyTransforms: applyTransforms, polygonArea: polygonArea,
    // Module B: Imaging
    getKernel: getKernel, convolve: convolve, convolveWithDetail: convolveWithDetail,
    convolutionAsMatrix: convolutionAsMatrix,
    // Module C: PageRank
    buildTransitionMatrix: buildTransitionMatrix, pageRank: pageRank,
    // Module D1: Regression
    linearRegression: linearRegression,
    // Module D2: PCA
    pca: pca,
    // Module D3: SVD
    svd: svd, svdApprox: svdApprox,
    // Module E: Hill Cipher
    textToNumbers: textToNumbers, numbersToText: numbersToText,
    hillEncrypt: hillEncrypt, hillDecrypt: hillDecrypt,
    validateHillKey: validateHillKey, generateRandomHillKey: generateRandomHillKey,
    knownPlaintextAttack: knownPlaintextAttack,
    // Module F: Cosine Similarity
    cosineSimilarity: cosineSimilarity, tfidfMatrix: tfidfMatrix,
    buildQueryVector: buildQueryVector, predictRating: predictRating,
    // Module G: Graph
    buildAdjacencyMatrix: buildAdjacencyMatrix, matPower: matPower,
    countTriangles: countTriangles, isConnected: isConnected
  };
})();
</script>
"#;
    Html(layout("LA Math Test", "test", "/", body))
}