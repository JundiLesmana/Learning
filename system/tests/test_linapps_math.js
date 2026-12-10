//! Unit tests for Linear Algebra Applications math functions
//! Run with: node test_linapps_math.js

const { LAMath } = require('./linapps_math.js');

function assertEqual(actual, expected, msg, tolerance = 1e-4) {
  if (typeof actual === 'number' && typeof expected === 'number') {
    if (Math.abs(actual - expected) > tolerance) {
      throw new Error(`${msg}: expected ${expected}, got ${actual}`);
    }
  } else if (Array.isArray(actual) && Array.isArray(expected)) {
    if (actual.length !== expected.length) {
      throw new Error(`${msg}: array length mismatch`);
    }
    for (let i = 0; i < actual.length; i++) {
      assertEqual(actual[i], expected[i], `${msg}[${i}]`, tolerance);
    }
  } else if (actual !== expected) {
    throw new Error(`${msg}: expected ${expected}, got ${actual}`);
  }
  console.log(`✓ ${msg}`);
}

function runTests() {
  console.log('=== Running Linear Algebra Applications Math Tests ===\n');

  // ============================================================
  // MODULE A: GRAPHICS (2D Transformations)
  // ============================================================
  console.log('--- Module A: Graphics ---');

  // Test 1: Rotation 90° on (1,0) -> (0,1)
  let R90 = LAMath.makeRotation(90);
  let v = [1, 0, 1];
  let v2 = LAMath.mat3MulVec(R90, v);
  assertEqual(v2[0], 0, 'Rotation 90° x');
  assertEqual(v2[1], 1, 'Rotation 90° y');

  // Test 2: Scale (2,3) then Translate (1,1) on (1,1) -> (3,4)
  let S = LAMath.makeScale(2, 3);
  let T = LAMath.makeTranslation(1, 1);
  let M_combined = LAMath.mat3Mul(T, S); // T * S (apply S first, then T)
  let v_test = [1, 1, 1];
  let v_result = LAMath.mat3MulVec(M_combined, v_test);
  assertEqual(v_result[0], 3, 'Scale then translate x');
  assertEqual(v_result[1], 4, 'Scale then translate y');

  // Test 3: Translate then Scale (reverse order) -> (4,6)
  let M_reverse = LAMath.mat3Mul(S, T); // S * T (apply T first, then S)
  let v_result2 = LAMath.mat3MulVec(M_reverse, v_test);
  assertEqual(v_result2[0], 4, 'Translate then scale x');
  assertEqual(v_result2[1], 6, 'Translate then scale y');

  // Test 4: Determinants
  let detScale = LAMath.mat3Det2x2(S);
  assertEqual(detScale, 6, 'det scale(2,3) = 6');

  let detRot = LAMath.mat3Det2x2(R90);
  assertEqual(detRot, 1, 'det rotation = 1');

  let Rfl = LAMath.makeReflection('x');
  let detRefl = LAMath.mat3Det2x2(Rfl);
  assertEqual(detRefl, -1, 'det reflection = -1');

  // Test 5: M⁻¹ * M = I
  let Minv = LAMath.mat3Inverse(M_combined);
  let I = LAMath.mat3Mul(Minv, M_combined);
  assertEqual(I[0][0], 1, 'M⁻¹M[0][0] = 1');
  assertEqual(I[0][1], 0, 'M⁻¹M[0][1] = 0');
  assertEqual(I[1][0], 0, 'M⁻¹M[1][0] = 0');
  assertEqual(I[1][1], 1, 'M⁻¹M[1][1] = 1');

  // Test 6: Polygon area (square 1x1)
  let square = [[0,0], [1,0], [1,1], [0,1]];
  let area = LAMath.polygonArea(square);
  assertEqual(area, 1, 'Square area = 1');

  // ============================================================
  // MODULE B: IMAGING (Convolution)
  // ============================================================
  console.log('\n--- Module B: Imaging ---');

  // 3x3 patch centered at 5
  let patch = [[1,2,3], [4,5,6], [7,8,9]];
  let img = [
    [0,0,0,0,0],
    [0,1,2,3,0],
    [0,4,5,6,0],
    [0,7,8,9,0],
    [0,0,0,0,0]
  ];

  // Box blur 3x3 at center (2,2) -> average of 1..9 = 5
  let box = LAMath.getKernel('box3');
  let result = LAMath.convolve(img, box.k, true, 'replicate');
  assertEqual(result[2][2], 5, 'Box blur center = 5');

  // Sobel X at center
  let sobelX = LAMath.getKernel('sobelX');
  result = LAMath.convolve(img, sobelX.k, false, 'replicate');
  // Gx = (-1*1 + 0*2 + 1*3) + (-2*4 + 0*5 + 2*6) + (-1*7 + 0*8 + 1*9)
  //    = (-1 + 0 + 3) + (-8 + 0 + 12) + (-7 + 0 + 9)
  //    = 2 + 4 + 2 = 8
  assertEqual(result[2][2], 8, 'Sobel X center = 8');

  // Sobel Y at center
  let sobelY = LAMath.getKernel('sobelY');
  result = LAMath.convolve(img, sobelY.k, false, 'replicate');
  // Gy = (-1*1 -2*2 -1*3) + (0*4 + 0*5 + 0*6) + (1*7 + 2*8 + 1*9)
  //    = (-1 -4 -3) + 0 + (7 + 16 + 9) = -8 + 32 = 24
  assertEqual(result[2][2], 24, 'Sobel Y center = 24');

  // Identity
  let ident = LAMath.getKernel('identity');
  result = LAMath.convolve(img, ident.k, false, 'replicate');
  assertEqual(result[2][2], 5, 'Identity center = 5');

  // Laplacian on linear gradient -> 0
  let lap = LAMath.getKernel('laplacian');
  result = LAMath.convolve(img, lap.k, false, 'replicate');
  assertEqual(result[2][2], 0, 'Laplacian on linear gradient = 0');

  // ============================================================
  // MODULE C: PAGERANK
  // ============================================================
  console.log('\n--- Module C: PageRank ---');

  // Links: A->B, A->C, B->C, C->A (0=A, 1=B, 2=C)
  let links = [
    { from: 0, to: 1 }, // A->B
    { from: 0, to: 2 }, // A->C
    { from: 1, to: 2 }, // B->C
    { from: 2, to: 0 }  // C->A
  ];
  let pr = LAMath.pageRank(3, links, 0.85, 1e-6, 100);
  // Expected: A ≈ 0.3878, B ≈ 0.2148, C ≈ 0.3974
  assertEqual(pr.r[0], 0.3878, 'PageRank A', 1e-3);
  assertEqual(pr.r[1], 0.2148, 'PageRank B', 1e-3);
  assertEqual(pr.r[2], 0.3974, 'PageRank C', 1e-3);
  let sum = pr.r.reduce((a,b) => a+b, 0);
  assertEqual(sum, 1, 'PageRank sum = 1', 1e-3);

  // d = 1 case
  let pr1 = LAMath.pageRank(3, links, 1.0, 1e-6, 100);
  // Expected: r = (0.4, 0.2, 0.4)
  assertEqual(pr1.r[0], 0.4, 'PageRank d=1 A', 1e-3);
  assertEqual(pr1.r[1], 0.2, 'PageRank d=1 B', 1e-3);
  assertEqual(pr1.r[2], 0.4, 'PageRank d=1 C', 1e-3);

  // Verify eigen: M * r = r for d=1
  let M = LAMath.buildTransitionMatrix(3, links);
  let Mr = LAMath.numMatMulVec(M, pr1.r);
  assertEqual(Mr[0], pr1.r[0], 'M*r = r (A)', 1e-3);
  assertEqual(Mr[1], pr1.r[1], 'M*r = r (B)', 1e-3);
  assertEqual(Mr[2], pr1.r[2], 'M*r = r (C)', 1e-3);

  // ============================================================
  // MODULE D1: LINEAR REGRESSION
  // ============================================================
  console.log('\n--- Module D1: Linear Regression ---');

  // Points: (1,2), (2,3), (3,5)
  let points = [{x:1, y:2}, {x:2, y:3}, {x:3, y:5}];
  let reg = LAMath.linearRegression(points, 1);
  // β = [1/3, 3/2] = [0.333..., 1.5]
  assertEqual(reg.beta[0], 1/3, 'Regression intercept β₀ = 1/3', 1e-3);
  assertEqual(reg.beta[1], 1.5, 'Regression slope β₁ = 3/2', 1e-3);
  // XᵀX = [[3,6],[6,14]], Xᵀy = [10,23]
  assertEqual(reg.XTX[0][0], 3, 'XTX[0][0] = 3');
  assertEqual(reg.XTX[0][1], 6, 'XTX[0][1] = 6');
  assertEqual(reg.XTX[1][0], 6, 'XTX[1][0] = 6');
  assertEqual(reg.XTX[1][1], 14, 'XTX[1][1] = 14');
  assertEqual(reg.XTy[0], 10, 'XTy[0] = 10');
  assertEqual(reg.XTy[1], 23, 'XTy[1] = 23');

  // Singular case: all x same
  let singularPoints = [{x:1, y:2}, {x:1, y:3}, {x:1, y:5}];
  let regSing = LAMath.linearRegression(singularPoints, 1);
  assertEqual(regSing.error !== undefined, true, 'Singular XTX detected');

  // ============================================================
  // MODULE D2: PCA
  // ============================================================
  console.log('\n--- Module D2: PCA ---');

  // Points: (1,1), (2,2), (3,3) - perfectly correlated
  let pcaPoints = [[1,1], [2,2], [3,3]];
  let pca = LAMath.pca(pcaPoints);
  // Covariance = [[1,1],[1,1]]
  assertEqual(pca.cov[0][0], 1, 'Cov[0][0] = 1', 1e-3);
  assertEqual(pca.cov[0][1], 1, 'Cov[0][1] = 1', 1e-3);
  assertEqual(pca.cov[1][0], 1, 'Cov[1][0] = 1', 1e-3);
  assertEqual(pca.cov[1][1], 1, 'Cov[1][1] = 1', 1e-3);
  // Eigenvalues: 2 and 0
  assertEqual(pca.eig[0].lambda, 2, 'Eigenvalue 1 = 2', 1e-3);
  assertEqual(pca.eig[1].lambda, 0, 'Eigenvalue 2 = 0', 1e-3);
  // PC1 = ±(1,1)/√2
  let v1 = pca.eig[0].vec;
  let norm = Math.sqrt(v1[0]*v1[0] + v1[1]*v1[1]);
  assertEqual(norm, 1, 'PC1 normalized', 1e-3);
  assertEqual(Math.abs(v1[0] - v1[1]), 0, 'PC1 components equal', 1e-3);
  // Explained variance 100%
  assertEqual(pca.explained[0], 1, 'Explained variance PC1 = 100%', 1e-3);

  // ============================================================
  // MODULE D3: SVD
  // ============================================================
  console.log('\n--- Module D3: SVD ---');

  // Matrix [[1,2],[2,4]] - rank 1
  let svdA = [[1,2], [2,4]];
  let svd = LAMath.svd(svdA);
  // Singular values: 5 and 0
  assertEqual(svd.singular[0], 5, 'Singular value 1 = 5', 1e-3);
  assertEqual(svd.singular[1], 0, 'Singular value 2 = 0', 1e-3);
  // Rank-1 approximation exact (error 0)
  let approx = LAMath.svdApprox(svdA, 1);
  assertEqual(approx.error, 0, 'Rank-1 approx error = 0', 1e-3);

  // ============================================================
  // MODULE E: HILL CIPHER
  // ============================================================
  console.log('\n--- Module E: Hill Cipher ---');

  // Key [[3,3],[2,5]]: det = 9, gcd(9,26) = 1, inv mod 26 of 9 = 3
  let K1 = [[3,3], [2,5]];
  let val1 = LAMath.validateHillKey(K1);
  assertEqual(val1.detMod, 9, 'Hill det mod 26 = 9');
  assertEqual(val1.gcd, 1, 'Hill gcd(9,26) = 1');
  assertEqual(val1.detInv, 3, 'Hill 9⁻¹ mod 26 = 3');
  assertEqual(val1.valid, true, 'Hill key valid');
  // K⁻¹ = [[15,17],[20,9]] mod 26
  assertEqual(val1.KInv[0][0], 15, 'K⁻¹[0][0] = 15');
  assertEqual(val1.KInv[0][1], 17, 'K⁻¹[0][1] = 17');
  assertEqual(val1.KInv[1][0], 20, 'K⁻¹[1][0] = 20');
  assertEqual(val1.KInv[1][1], 9, 'K⁻¹[1][1] = 9');

  // Encrypt "HELP" -> "HIAT"
  let enc = LAMath.hillEncrypt('HELP', K1, 2);
  assertEqual(enc.ciphertext, 'HIAT', 'HELP encrypted = HIAT');

  // Decrypt "HIAT" -> "HELP"
  let dec = LAMath.hillDecrypt('HIAT', K1, 2);
  assertEqual(dec.plaintext, 'HELP', 'HIAT decrypted = HELP');

  // Invalid key: [[2,3],[4,5]] det = -2 ≡ 24, gcd(24,26) = 2
  let K2 = [[2,3], [4,5]];
  let val2 = LAMath.validateHillKey(K2);
  assertEqual(val2.detMod, 24, 'Invalid key det mod 26 = 24');
  assertEqual(val2.gcd, 2, 'Invalid key gcd(24,26) = 2');
  assertEqual(val2.valid, false, 'Invalid key rejected');

  // ============================================================
  // MODULE F: COSINE SIMILARITY
  // ============================================================
  console.log('\n--- Module F: Cosine Similarity ---');

  // (3,4) and (4,3) -> 0.96
  let cos1 = LAMath.cosineSimilarity([3,4], [4,3]);
  assertEqual(cos1.similarity, 0.96, 'cos(3,4)-(4,3) = 0.96', 1e-3);

  // (1,0) and (0,1) -> 0
  let cos2 = LAMath.cosineSimilarity([1,0], [0,1]);
  assertEqual(cos2.similarity, 0, 'cos(1,0)-(0,1) = 0', 1e-3);

  // (1,2,0) and (2,4,0) -> 1 (parallel)
  let cos3 = LAMath.cosineSimilarity([1,2,0], [2,4,0]);
  assertEqual(cos3.similarity, 1, 'cos parallel = 1', 1e-3);

  // Zero vector -> undefined
  let cos4 = LAMath.cosineSimilarity([0,0], [1,2]);
  assertEqual(cos4.error !== undefined, true, 'Zero vector rejected');

  // ============================================================
  // MODULE G: GRAPH
  // ============================================================
  console.log('\n--- Module G: Graph ---');

  // Triangle K3
  let edges = [[0,1], [1,2], [2,0]];
  let A = LAMath.buildAdjacencyMatrix(3, edges);
  // A² diagonal = 2
  let A2 = LAMath.matPower(A, 2);
  assertEqual(A2[0][0].toDec(), 2, 'A²[0][0] = 2');
  assertEqual(A2[1][1].toDec(), 2, 'A²[1][1] = 2');
  assertEqual(A2[2][2].toDec(), 2, 'A²[2][2] = 2');
  // trace(A³) = 6, triangles = 1
  let triangles = LAMath.countTriangles(A);
  assertEqual(triangles, 1, 'K3 has 1 triangle');

  // Connected
  assertEqual(LAMath.isConnected(A), true, 'K3 is connected');

  console.log('\n=== All tests passed! ===');
}

runTests();