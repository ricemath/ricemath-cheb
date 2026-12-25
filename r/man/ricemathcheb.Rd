\name{ricemathcheb}
\alias{ricemathcheb}
\alias{chebyshev_points_first}
\alias{chebyshev_points_second}
\alias{barycentric_weights_first}
\alias{barycentric_weights_second}
\alias{clenshaw_curtis_weights}
\alias{fejer_weights}
\alias{values_to_coeffs}
\alias{coeffs_to_values}
\alias{values_first_to_coeffs}
\alias{coeffs_to_values_first}
\alias{values_to_coeffs_u}
\alias{coeffs_to_values_u}
\alias{eval_series_u}
\alias{amplitude_phase}
\alias{series_multiply_x}
\alias{series_from_monomial}
\alias{series_to_monomial}
\alias{eval_series}
\alias{barycentric_eval}
\alias{barycentric_eval_first}
\alias{barycentric_derivative}
\alias{barycentric_derivative_first}
\alias{eval_series_on}
\alias{derivative_at}
\alias{definite_integral}
\alias{integral_between}
\alias{derivative}
\alias{integral}
\alias{derivative_n}
\alias{series_add}
\alias{series_multiply}
\alias{series_quotient}
\alias{series_compose}
\alias{roots}
\alias{series_extrema}
\alias{hessenberg_eigenvalues}
\alias{from_fn}
\alias{from_fn_adaptive}
\alias{minimax}
\alias{minimax_weighted}
\alias{minimax_work_len}
\alias{cheb_version}
\title{Chebyshev series from the ricemath-cheb C library}
\description{
Build, evaluate, differentiate, integrate and combine Chebyshev series. Each function calls the
ricemath-cheb C library and gives the same numbers as the other languages of the library.
}
\usage{
chebyshev_points_first(n)
chebyshev_points_second(n)
barycentric_weights_first(n)
barycentric_weights_second(n)
clenshaw_curtis_weights(n)
fejer_weights(n)
values_to_coeffs(x)
coeffs_to_values(x)
values_first_to_coeffs(x)
coeffs_to_values_first(x)
values_to_coeffs_u(x, std_dev)
coeffs_to_values_u(x, std_dev)
eval_series_u(coeffs, std_dev, x)
amplitude_phase(re, re_std, im, im_std)
series_multiply_x(x)
series_from_monomial(x)
series_to_monomial(coeffs)
eval_series(x, t)
barycentric_eval(x, t)
barycentric_eval_first(x, t)
barycentric_derivative(x, t)
barycentric_derivative_first(x, t)
eval_series_on(interval, coeffs, t)
derivative_at(interval, coeffs, t)
definite_integral(interval, coeffs)
integral_between(interval, coeffs, u, v)
derivative(interval, coeffs)
integral(interval, coeffs)
derivative_n(interval, coeffs, m)
series_add(a, b)
series_multiply(a, b, n = length(a) + length(b) - 1)
series_quotient(a, b, n = max(length(a), length(b)))
series_compose(f, g, n)
roots(interval, coeffs)
series_extrema(interval, coeffs)
hessenberg_eigenvalues(h)
from_fn(f, interval, n)
from_fn_adaptive(f, interval, tol, capacity = 4097)
minimax(f, interval, degree, tol = 1e-3, max_iter = 60)
minimax_weighted(f, w, interval, degree, tol = 1e-3, max_iter = 60)
minimax_work_len(degree)
cheb_version()
}
\arguments{
\item{n, m}{A whole number: a count of points or coefficients, or a count of derivatives.}
\item{x, a, b, f, g, coeffs}{Numeric vectors: values or Chebyshev coefficients, lowest degree first. For from_fn, f is an R function.}
\item{std_dev}{Standard deviations of the input numbers; one number applies to all.}
\item{re, re_std, im, im_std}{One number each: the real part, the imaginary part and their standard deviations.}
\item{t, u, v}{Numbers where to evaluate.}
\item{interval}{Two numbers a and b with a smaller than b.}
\item{h}{A square numeric matrix in upper Hessenberg form.}
\item{tol}{The size below which coefficients count as zero; more than 0 and less than 1.}
\item{capacity}{The most coefficients that from_fn_adaptive may use.}
\item{w}{The weight function of minimax_weighted. It must be positive.}
\item{degree}{The degree of the best polynomial, 0 to 50.}
\item{max_iter}{The most exchange steps of minimax.}
}
\value{A numeric vector or one number. roots gives the real roots in the interval. series_extrema gives the minimum and maximum places and values. hessenberg_eigenvalues gives a complex vector. The functions with the ending _u give a list with the fields value and std_dev. amplitude_phase gives amplitude, amplitude_std, phase and phase_std.}
\details{A call that the C library rejects stops with an error of class ricemath_cheb_error. The error holds the fields status, status_name, field and reason. R keeps running.}
\examples{
chebyshev_points_second(3)
eval_series(c(0, 0, 1), 0.5)
}
