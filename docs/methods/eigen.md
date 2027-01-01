# Methods: eigen

## hessenberg_eigenvalues

All eigenvalues of a real `n` by `n` upper Hessenberg matrix `h` (row major, overwritten). The code checks every entry as finite. It then sets entries below the first subdiagonal to zero. QR arithmetic uses only the Hessenberg band.

**Steps.** Francis double-shift QR step with Householder reflectors of length 3 (one of length 2 at the block end) on the active block. The shifts are the eigenvalues of the trailing 2 by 2 block. After 10 and after 20 steps without deflation, the step uses an exceptional shift. Deflation sets `h[i, i-1]` to 0 when it is small against its neighbours on the diagonal (see the doc comment for the exact test). Blocks of size 1 and 2 give the eigenvalues; a 2 by 2 block uses its characteristic polynomial, and a complex pair has both signs of the imaginary part. After `30 n` steps in total the function returns `NoConvergence`.

**Source.** The method is in Golub and Van Loan, Matrix Computations (4th ed.). Not read: `read: none`, locator missing. The code is written from the mathematics. Gap.
