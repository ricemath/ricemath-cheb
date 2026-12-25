# Copyright (c) 2026 Kevin J. Rice
# R functions of ricemathcheb. Each function calls the C library of capi/ through one .Call entry.

.max_len <- 4097
.work_cap <- 300

.num <- function(x, name) {
  if (!is.numeric(x) && !is.logical(x)) {
    stop(sprintf("`%s` must be a numeric vector", name), call. = FALSE)
  }
  as.double(x)
}

.size <- function(n, name) {
  if (!is.numeric(n) || length(n) != 1L || is.na(n) || n < 0 || n != floor(n)) {
    stop(sprintf("`%s` must be one whole number, zero or more", name), call. = FALSE)
  }
  as.double(min(n, .max_len + 1))
}

.fail <- function(status, status_name, field, reason) {
  msg <- sprintf("ricemath-cheb: %s at `%s`: %s", status_name, field, reason)
  stop(structure(
    class = c("ricemath_cheb_error", "error", "condition"),
    list(message = msg, call = NULL, status = as.integer(status), status_name = status_name,
         field = field, reason = reason)
  ))
}

.call <- function(op, interval = numeric(), x = numeric(), y = numeric(), sc = numeric(),
                  m = 0, nout = 0, nwork = 0) {
  res <- .Call(rmc_call, as.integer(op), interval, x, y, sc, as.double(m), as.double(nout),
               as.double(nwork))
  if (res$status != 0L) .fail(res$status, res$status_name, res$field, res$reason)
  res
}

.interval <- function(interval) {
  interval <- .num(interval, "interval")
  if (length(interval) != 2L) stop("`interval` must hold two numbers, a and b", call. = FALSE)
  interval
}

.points_like <- function(op) {
  force(op)
  function(n) {
    n <- .size(n, "n")
    .call(op, nout = n)$out
  }
}

.map_vec <- function(op, name, nout_extra = 0) {
  force(op)
  function(x) {
    x <- .num(x, name)
    .call(op, x = x, nout = length(x) + nout_extra)$out
  }
}

.point_eval <- function(op) {
  force(op)
  function(x, t) {
    x <- .num(x, "coeffs")
    t <- .num(t, "x")
    vapply(t, function(one) .call(op, x = x, sc = one)$value, numeric(1))
  }
}

.interval_eval <- function(op) {
  force(op)
  function(interval, coeffs, t) {
    interval <- .interval(interval)
    coeffs <- .num(coeffs, "coeffs")
    t <- .num(t, "t")
    vapply(t, function(one) .call(op, interval = interval, x = coeffs, sc = one)$value, numeric(1))
  }
}

.work_for <- function(len) {
  d <- min(max(len - 1, 0), .work_cap)
  d * d + 2 * d
}

chebyshev_points_first <- .points_like(0)
chebyshev_points_second <- .points_like(1)
barycentric_weights_first <- .points_like(2)
barycentric_weights_second <- .points_like(3)
clenshaw_curtis_weights <- .points_like(4)
fejer_weights <- .points_like(5)

values_to_coeffs <- .map_vec(10, "values")
coeffs_to_values <- .map_vec(11, "coeffs")
values_first_to_coeffs <- .map_vec(12, "values")
coeffs_to_values_first <- .map_vec(13, "coeffs")
series_multiply_x <- .map_vec(14, "coeffs", 1)
series_from_monomial <- .map_vec(15, "a")

.map_vec_u <- function(op, name) {
  force(op)
  function(x, std_dev) {
    x <- .num(x, name)
    std_dev <- .num(std_dev, "std_dev")
    n <- length(x)
    res <- .call(op, x = x, y = std_dev, nout = 2 * n)
    list(value = res$out[seq_len(n)], std_dev = res$out[n + seq_len(n)])
  }
}

values_to_coeffs_u <- .map_vec_u(16, "values")
coeffs_to_values_u <- .map_vec_u(17, "coeffs")

series_to_monomial <- function(coeffs) {
  coeffs <- .num(coeffs, "coeffs")
  .call(52, x = coeffs, nout = length(coeffs), nwork = 2 * length(coeffs))$out
}

# Work length of the fast transforms: the same rule as fast_work_len of the C library.
.fast_work <- function(n) {
  l <- 2 * n
  2 * l + 4 * 2^ceiling(log2(max(2 * l - 1, 1)))
}

.fast_vec <- function(op, name) {
  force(op)
  function(x) {
    x <- .num(x, name)
    .call(op, x = x, nout = length(x), nwork = if (length(x) > 16777216) 0 else .fast_work(length(x)))$out
  }
}

values_to_coeffs_fast <- .fast_vec(80, "values")
values_first_to_coeffs_fast <- .fast_vec(81, "values")
coeffs_to_values_fast <- .fast_vec(82, "coeffs")
coeffs_to_values_first_fast <- .fast_vec(83, "coeffs")

amplitude_phase <- function(re, re_std, im, im_std) {
  args <- c(re, re_std, im, im_std)
  if (length(args) != 4L) stop("each argument must be one number", call. = FALSE)
  res <- .call(84, x = .num(args, "re"), nout = 4)$out
  stats::setNames(res, c("amplitude", "amplitude_std", "phase", "phase_std"))
}

eval_series <- .point_eval(20)

eval_series_u <- function(coeffs, std_dev, x) {
  coeffs <- .num(coeffs, "coeffs")
  std_dev <- .num(std_dev, "std_dev")
  x <- .num(x, "x")
  one <- function(t) {
    res <- .call(25, x = coeffs, y = std_dev, sc = t, nout = 1)
    c(res$value, res$out[1])
  }
  both <- vapply(x, one, numeric(2))
  list(value = both[1, ], std_dev = both[2, ])
}
barycentric_eval <- .point_eval(21)
barycentric_eval_first <- .point_eval(22)
barycentric_derivative <- .point_eval(23)
barycentric_derivative_first <- .point_eval(24)
eval_series_on <- .interval_eval(30)
derivative_at <- .interval_eval(31)

definite_integral <- function(interval, coeffs) {
  .call(32, interval = .interval(interval), x = .num(coeffs, "coeffs"))$value
}

integral_between <- function(interval, coeffs, u, v) {
  u <- .num(u, "u")
  v <- .num(v, "v")
  if (length(u) != 1L || length(v) != 1L) stop("`u` and `v` must be single numbers", call. = FALSE)
  .call(33, interval = .interval(interval), x = .num(coeffs, "coeffs"), sc = c(u, v))$value
}

derivative <- function(interval, coeffs) {
  coeffs <- .num(coeffs, "coeffs")
  .call(40, interval = .interval(interval), x = coeffs, nout = length(coeffs))$out
}

integral <- function(interval, coeffs) {
  coeffs <- .num(coeffs, "coeffs")
  .call(41, interval = .interval(interval), x = coeffs, nout = length(coeffs) + 1)$out
}

derivative_n <- function(interval, coeffs, m) {
  coeffs <- .num(coeffs, "coeffs")
  m <- .size(m, "m")
  .call(42, interval = .interval(interval), x = coeffs, m = m, nout = length(coeffs))$out
}

series_add <- function(a, b) {
  a <- .num(a, "a")
  b <- .num(b, "b")
  .call(50, x = a, y = b, nout = max(length(a), length(b)))$out
}

series_multiply <- function(a, b, n = length(a) + length(b) - 1) {
  a <- .num(a, "a")
  b <- .num(b, "b")
  .call(51, x = a, y = b, nout = .size(n, "n"))$out
}

series_quotient <- function(a, b, n = max(length(a), length(b))) {
  a <- .num(a, "a")
  b <- .num(b, "b")
  n <- .size(n, "n")
  .call(53, x = a, y = b, nout = n, nwork = 2 * n)$out
}

series_compose <- function(f, g, n = max(1, (length(f) - 1) * (length(g) - 1) + 1)) {
  f <- .num(f, "f")
  g <- .num(g, "g")
  n <- .size(n, "n")
  .call(54, x = f, y = g, nout = n, nwork = 2 * n)$out
}

roots <- function(interval, coeffs) {
  coeffs <- .num(coeffs, "coeffs")
  n <- min(length(coeffs), .work_cap)
  res <- .call(60, interval = .interval(interval), x = coeffs, nout = n, nwork = .work_for(length(coeffs)))
  res$out[seq_len(res$count)]
}

series_extrema <- function(interval, coeffs) {
  coeffs <- .num(coeffs, "coeffs")
  res <- .call(61, interval = .interval(interval), x = coeffs, nout = 4,
               nwork = length(coeffs) + .work_for(length(coeffs)))
  stats::setNames(res$out, c("min_location", "min_value", "max_location", "max_value"))
}

amplitude_phase <- function(re, re_std, im, im_std) {
  x <- c(.num(re, "re"), .num(re_std, "re_std"), .num(im, "im"), .num(im_std, "im_std"))
  if (length(x) != 4L) stop("each argument must be one number", call. = FALSE)
  res <- .call(26, x = x, nout = 4)$out
  stats::setNames(res, c("amp", "amp_std", "phase", "phase_std"))
}

hessenberg_eigenvalues <- function(h) {
  if (!is.matrix(h) || nrow(h) != ncol(h)) stop("`h` must be a square matrix", call. = FALSE)
  n <- nrow(h)
  # The C library reads the matrix row by row; R stores it column by column.
  res <- .call(70, x = .num(as.vector(t(h)), "h"), m = n, nout = n)
  complex(real = res$out[seq_len(n)], imaginary = res$out[n + seq_len(n)])
}

.sample <- function(f, interval, n) {
  f <- match.fun(f)
  points <- chebyshev_points_second(n)
  x <- (interval[1] + interval[2]) / 2 + (interval[2] - interval[1]) / 2 * points
  values <- vapply(x, function(one) {
    v <- f(one)
    if (!is.numeric(v) || length(v) != 1L || !is.finite(v)) {
      .fail(1L, "invalid_input", "f", "the function must return one finite number")
    }
    as.double(v)
  }, numeric(1))
  values
}

from_fn <- function(f, interval, n) {
  interval <- .interval(interval)
  n <- .size(n, "n")
  values <- .sample(f, interval, n)
  values_to_coeffs(values)
}

from_fn_adaptive <- function(f, interval, tol, capacity = .max_len) {
  interval <- .interval(interval)
  if (!is.numeric(tol) || length(tol) != 1L || !is.finite(tol) || tol <= 0 || tol >= 1) {
    .fail(1L, "invalid_input", "tol", "must be greater than 0 and less than 1")
  }
  cap <- min(.size(capacity, "capacity"), .max_len)
  if (cap < 33) .fail(4L, "slice_too_short", "coeffs", "needs room for 33 coefficients")
  largest <- 17
  while (2 * largest - 1 <= cap) largest <- 2 * largest - 1
  previous <- FALSE
  n <- 17
  while (n <= largest) {
    values <- .sample(f, interval, n)
    coeffs <- values_to_coeffs(values)
    th <- max(abs(values)) * max(tol, 8 * sqrt(n) * .Machine$double.eps)
    resolved <- all(abs(coeffs[(n %/% 2 + 1):n]) <= th)
    if (resolved && previous) {
      keep <- which(abs(coeffs) > th)
      len <- if (length(keep)) max(keep) else 1L
      return(coeffs[seq_len(len)])
    }
    previous <- resolved
    n <- 2 * n - 1
  }
  .fail(6L, "no_convergence", "f", "no consecutive resolved sizes within the coefficient capacity")
}

cheb_version <- function() .Call(rmc_version)

minimax_work_len <- function(degree) {
  degree <- .size(degree, "degree")
  n <- .Call(rmc_minimax_work_len, degree)
  if (n < 0) .fail(2L, "too_large", "degree", "the degree is above 50")
  n
}

.minimax <- function(f, w, interval, degree, tol, max_iter) {
  interval <- .interval(interval)
  degree <- .size(degree, "degree")
  f <- match.fun(f)
  if (!is.null(w)) w <- match.fun(w)
  if (!is.numeric(tol) || length(tol) != 1L) stop("`tol` must be one number", call. = FALSE)
  res <- .Call(rmc_minimax, f, w, interval, degree, as.double(tol), .size(max_iter, "max_iter"))
  if (res$callback_failed == 1L) {
    stop("ricemath-cheb: the R function raised an error", call. = FALSE)
  }
  if (res$callback_failed == 2L || res$status != 0L) {
    if (res$status == 0L) .fail(1L, "invalid_input", "f", "the function must return one number")
    .fail(res$status, res$status_name, res$field, res$reason)
  }
  list(coeffs = res$coeffs, levelled_error = res$levelled_error, max_error = res$max_error,
       iterations = res$iterations, converged = res$stop == 0L)
}

minimax <- function(f, interval, degree, tol = 1e-3, max_iter = 60) {
  .minimax(f, NULL, interval, degree, tol, max_iter)
}

minimax_weighted <- function(f, w, interval, degree, tol = 1e-3, max_iter = 60) {
  .minimax(f, w, interval, degree, tol, max_iter)
}
