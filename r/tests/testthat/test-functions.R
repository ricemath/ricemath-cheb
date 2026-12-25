iv <- c(-1, 1)

test_that("Given the C library, when points are asked, then the results are exact in known cases", {
  expect_equal(chebyshev_points_second(3), c(-1, 0, 1))
  expect_equal(chebyshev_points_first(1), 0)
  expect_equal(length(clenshaw_curtis_weights(5)), 5)
  expect_equal(sum(fejer_weights(8)), 2, tolerance = 1e-14)
  expect_equal(sum(clenshaw_curtis_weights(9)), 2, tolerance = 1e-14)
})

test_that("Given T2, when evaluated, then the result is 2 x^2 - 1", {
  expect_equal(eval_series(c(0, 0, 1), 0.5), -0.5, tolerance = 1e-15)
  expect_equal(eval_series_on(c(0, 2), c(0, 0, 1), c(0.5, 1)), c(-0.5, -1), tolerance = 1e-15)
  expect_equal(eval_series(c(0, 0, 1), numeric()), numeric())
})

test_that("Given values, when changed to coefficients and back, then they return", {
  v <- c(1, 4, 2, 8, 5)
  expect_equal(coeffs_to_values(values_to_coeffs(v)), v, tolerance = 1e-13)
  expect_equal(coeffs_to_values_first(values_first_to_coeffs(v)), v, tolerance = 1e-13)
})

test_that("Given a series, when differentiated and integrated, then calculus rules hold", {
  c3 <- c(1, 2, 3, 4)
  expect_equal(length(derivative(iv, c3)), 4)
  expect_equal(length(integral(iv, c3)), 5)
  expect_equal(definite_integral(iv, c(2)), 4, tolerance = 1e-14)
  expect_equal(integral_between(iv, c(2), -1, 0.5), 3, tolerance = 1e-14)
  expect_equal(derivative_at(iv, c(0, 1), 0.3), 1, tolerance = 1e-14)
  expect_equal(derivative_n(iv, c(0, 0, 0, 1), 0), c(0, 0, 0, 1))
})

test_that("Given two series, when added and multiplied, then the algebra is right", {
  expect_equal(series_add(c(1, 2), c(1, 1, 1)), c(2, 3, 1))
  # T1 * T1 = (T0 + T2) / 2
  expect_equal(series_multiply(c(0, 1), c(0, 1)), c(0.5, 0, 0.5), tolerance = 1e-14)
  expect_equal(series_multiply_x(c(1)), c(0, 1))
  expect_equal(series_from_monomial(c(0, 0, 1)), c(0.5, 0, 0.5), tolerance = 1e-14)
  expect_equal(series_to_monomial(c(0.5, 0, 0.5)), c(0, 0, 1), tolerance = 1e-14)
})

test_that("Given T2, when roots and extrema are asked, then they are known values", {
  r <- sort(roots(iv, c(0, 0, 1)))
  expect_equal(r, c(-sqrt(0.5), sqrt(0.5)), tolerance = 1e-12)
  e <- series_extrema(iv, c(0, 0, 1))
  expect_equal(unname(e[["max_value"]]), 1, tolerance = 1e-12)
  expect_equal(unname(e[["min_value"]]), -1, tolerance = 1e-12)
})

test_that("Given a matrix, when eigenvalues are asked, then they are right", {
  h <- matrix(c(2, 0, 0, 3), 2)
  ev <- hessenberg_eigenvalues(h)
  expect_equal(sort(Re(ev)), c(2, 3), tolerance = 1e-14)
  expect_equal(Im(ev), c(0, 0))
})

test_that("Given a function, when from_fn builds a series, then it matches the function", {
  co <- from_fn(function(x) x^2, iv, 5)
  expect_equal(eval_series(co, 0.3), 0.09, tolerance = 1e-13)
  ad <- from_fn_adaptive(function(x) x^2, iv, 1e-12)
  expect_equal(length(ad), 3)
  expect_equal(ad[1], 0.5, tolerance = 1e-12)
})

test_that("Given barycentric values, when evaluated, then they interpolate", {
  p <- chebyshev_points_second(6)
  v <- p^3
  expect_equal(barycentric_eval(v, 0.4), 0.064, tolerance = 1e-13)
  expect_equal(length(barycentric_derivative(v, 0.4)), 1)
})

test_that("Given quotient and compose, when called, then the series are right", {
  q <- series_quotient(c(0, 0, 1), c(1), 3)
  expect_equal(q, c(0, 0, 1), tolerance = 1e-13)
  cp <- series_compose(c(0, 0, 1), c(0, 1), 3)
  expect_equal(cp, c(0, 0, 1), tolerance = 1e-13)
})

test_that("Given version, when asked, then it is text", {
  expect_type(cheb_version(), "character")
})

test_that("Given input the C library rejects, when called, then R gets an error and keeps running", {
  e <- tryCatch(chebyshev_points_second(0), error = function(e) e)
  expect_s3_class(e, "ricemath_cheb_error")
  expect_true(e$status != 0L)
  expect_error(eval_series(numeric(), 0.5), class = "ricemath_cheb_error")
  expect_error(eval_series_on(c(1, 1), c(1, 2), 0), class = "ricemath_cheb_error")
  expect_error(eval_series_on(c(2, 1), c(1, 2), 0), class = "ricemath_cheb_error")
  expect_error(eval_series(c(1, NA), 0.5), class = "ricemath_cheb_error")
  expect_error(chebyshev_points_second(5000), class = "ricemath_cheb_error")
  expect_error(from_fn_adaptive(function(x) x, iv, 2), class = "ricemath_cheb_error")
  expect_error(from_fn(function(x) NaN, iv, 5), class = "ricemath_cheb_error")
  expect_error(chebyshev_points_second(-1))
  expect_error(eval_series("a", 1))
  expect_equal(chebyshev_points_second(2), c(-1, 1))
})

test_that("Given an empty series, when evaluated, then the error names its kind and argument", {
  e <- tryCatch(eval_series(numeric(), 0.5), ricemath_cheb_error = function(e) e)
  expect_equal(e$status_name, "empty_slice")
  expect_equal(e$field, "coeffs")
})

test_that("Given numbers with an uncertainty, when the _u functions run, then values equal the plain functions and the error bars are right", {
  v <- c(1, 4, 2, 8, 5)
  r <- values_to_coeffs_u(v, 0)
  expect_equal(r$value, values_to_coeffs(v), tolerance = 1e-14)
  expect_equal(r$std_dev, numeric(5))
  b <- coeffs_to_values_u(r$value, rep(0.1, 5))
  expect_equal(b$value, coeffs_to_values(r$value), tolerance = 1e-14)
  expect_true(all(b$std_dev > 0))
  e <- eval_series_u(c(0, 0, 1), c(0.1, 0.1, 0.1), 0.5)
  expect_equal(e$value, -0.5, tolerance = 1e-15)
  # s^2 = 0.1^2 (T0^2 + T1(0.5)^2 + T2(0.5)^2)
  expect_equal(e$std_dev, 0.1 * sqrt(1 + 0.25 + 0.25), tolerance = 1e-14)
  expect_equal(amplitude_phase(3, 0.1, 4, 0.1)[["amplitude"]], 5, tolerance = 1e-14)
})

test_that("Given an invalid input, when a _u function is called, then the caller gets a ricemath_cheb_error", {
  expect_error(values_to_coeffs_u(c(1, NaN), 0), class = "ricemath_cheb_error")
  expect_error(coeffs_to_values_u(numeric(), 0), class = "ricemath_cheb_error")
  expect_error(eval_series_u(c(1, 2), c(-1), 0.5), class = "ricemath_cheb_error")
  expect_error(amplitude_phase(1, 1, 1, 1), class = "ricemath_cheb_error")
})
