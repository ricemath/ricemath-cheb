bound <- function(s) switch(s, "pi" = pi, "pi/2" = pi / 2, as.numeric(s))

test_that("Given the reference rows of tests/data/remez.tsv, when fitted, then they agree", {
  path <- file.path(dirname(fixture_path("")), "data", "remez.tsv")
  if (!file.exists(path)) skip("repository reference data not found")
  lines <- readLines(path)
  lines <- lines[!startsWith(lines, "#")]
  expect_equal(length(lines), 29)
  for (line in lines) {
    p <- strsplit(line, "\t", fixed = TRUE)[[1]]
    a <- bound(p[2]); b <- bound(p[3]); n <- as.integer(p[4]); e <- as.numeric(p[5])
    want <- if (length(p) > 5) as.numeric(strsplit(p[6], ",", fixed = TRUE)[[1]]) else numeric()
    r <- switch(p[1],
      exp = minimax(exp, c(a, b), n, 1e-8),
      sin = minimax(sin, c(a, b), n, 1e-8),
      abs = minimax(abs, c(a, b), n, 1e-8),
      monomial = minimax(function(x) x^(n + 1), c(a, b), n, 1e-8),
      exp_rel = minimax_weighted(exp, function(x) exp(-x), c(a, b), n, 1e-8))
    slack <- 1e-8 * e + 5e-14
    expect_lte(r$levelled_error, e + slack)
    expect_gte(r$max_error, e - slack)
    expect_lte(abs(r$levelled_error - e), 2e-8 * e + 5e-14)
    for (k in seq_along(want)) expect_lte(abs(r$coeffs[k] - want[k]), 1e-7 * e + 5e-14)
  }
})

test_that("Given a bad degree or a failing function, when called, then an error is raised", {
  expect_error(minimax_work_len(51), class = "ricemath_cheb_error")
  expect_error(minimax(function(x) NaN, c(-1, 1), 2), class = "ricemath_cheb_error")
  expect_error(minimax(function(x) stop("boom"), c(-1, 1), 2), "raised an error")
  expect_equal(minimax_work_len(2), 30)
})
