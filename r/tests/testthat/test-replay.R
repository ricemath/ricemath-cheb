eps <- 2^-52

test_that("Given eval.tsv, when eval_series_on runs, then each row is within its bound", {
  rows <- read_fixture("eval.tsv")
  expect_gt(nrow(rows), 100)
  bad <- 0
  for (i in seq_len(nrow(rows))) {
    r <- rows[i, ]
    coeffs <- split_numbers(r$coeffs)
    y <- eval_series_on(c(as.numeric(r$a), as.numeric(r$b)), coeffs, as.numeric(r$t))
    bound <- as.numeric(r$k) * eps * (as.numeric(r$csum) + as.numeric(r$dterm))
    if (!(abs(y - as.numeric(r$o)) <= bound)) bad <- bad + 1
    if (as.numeric(r$a) == -1 && as.numeric(r$b) == 1) {
      y2 <- eval_series(coeffs, as.numeric(r$t))
      if (!(abs(y2 - as.numeric(r$o)) <= bound)) bad <- bad + 1
    }
  }
  expect_equal(bad, 0)
})

test_that("Given points.tsv, when points and weights are built, then each row is within k eps", {
  rows <- read_fixture("points.tsv")
  expect_gt(nrow(rows), 100)
  bad <- 0
  for (kind in c("first", "second")) {
    sub <- rows[rows$kind == kind, ]
    for (n in unique(as.integer(sub$n))) {
      s <- sub[as.integer(sub$n) == n, ]
      if (kind == "first") {
        p <- chebyshev_points_first(n)
        w <- barycentric_weights_first(n)
      } else {
        p <- chebyshev_points_second(n)
        w <- barycentric_weights_second(n)
      }
      j <- as.integer(s$j) + 1L
      k <- as.numeric(s$k)
      bad <- bad + sum(abs(p[j] - as.numeric(s$x)) > k * eps) + sum(abs(w[j] - as.numeric(s$w)) > k * eps)
    }
  }
  expect_equal(bad, 0)
})

test_that("Given coeffs.tsv, when values become coefficients, then the fixture coefficients appear", {
  rows <- read_fixture("coeffs.tsv")
  expect_gt(nrow(rows), 10)
  for (i in seq_len(nrow(rows))) {
    r <- rows[i, ]
    values <- split_numbers(r$values)
    coeffs <- split_numbers(r$coeffs)
    got <- if (r$kind == "first") values_first_to_coeffs(values) else values_to_coeffs(values)
    tol <- as.numeric(r$k_vc) * eps * (as.numeric(r$vscale) + 1)
    expect_true(all(abs(got - coeffs) <= tol), info = paste(r$kind, r$n))
  }
})
