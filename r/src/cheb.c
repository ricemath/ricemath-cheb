/* Copyright (c) 2026 Kevin J. Rice. One .Call entry for the C library of capi/. */
#define R_NO_REMAP
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <string.h>

#include "ricemath_cheb.h"

typedef int32_t (*fn_out)(rm_cheb_slice_mut, rm_cheb_error_detail *);
typedef int32_t (*fn_vec_out)(rm_cheb_slice, rm_cheb_slice_mut, rm_cheb_error_detail *);
typedef int32_t (*fn_vec_x)(rm_cheb_slice, double, double *, rm_cheb_error_detail *);
typedef int32_t (*fn_iv_x)(rm_cheb_interval, rm_cheb_slice, double, double *, rm_cheb_error_detail *);
typedef int32_t (*fn_iv_vec_out)(rm_cheb_interval, rm_cheb_slice, rm_cheb_slice_mut, rm_cheb_error_detail *);
typedef int32_t (*fn_vec2_out)(rm_cheb_slice, rm_cheb_slice, rm_cheb_slice_mut, rm_cheb_error_detail *);
typedef int32_t (*fn_vec2_out_work)(rm_cheb_slice, rm_cheb_slice, rm_cheb_slice_mut, rm_cheb_slice_mut,
                                    rm_cheb_error_detail *);

static rm_cheb_slice in_slice(SEXP x) {
  rm_cheb_slice s;
  s.ptr = REAL(x);
  s.len = (size_t)Rf_xlength(x);
  return s;
}

static rm_cheb_slice_mut buffer(double *p, R_xlen_t n) {
  rm_cheb_slice_mut s;
  s.ptr = p;
  s.len = (size_t)n;
  return s;
}

static double *make(R_xlen_t n) {
  double *p = (double *)R_alloc((size_t)(n > 0 ? n : 1), sizeof(double));
  memset(p, 0, (size_t)(n > 0 ? n : 1) * sizeof(double));
  return p;
}

static SEXP named_list(SEXP status, SEXP out, SEXP value, SEXP count, const rm_cheb_error_detail *d) {
  const char *names[] = {"status", "out", "value", "count", "status_name", "field", "reason", ""};
  SEXP res = PROTECT(Rf_mkNamed(VECSXP, names));
  SET_VECTOR_ELT(res, 0, status);
  SET_VECTOR_ELT(res, 1, out);
  SET_VECTOR_ELT(res, 2, value);
  SET_VECTOR_ELT(res, 3, count);
  int st = Rf_asInteger(status);
  SET_VECTOR_ELT(res, 4, Rf_mkString(rm_cheb_status_name(st)));
  char field[33], reason[129];
  memcpy(field, d->field, 32);
  field[32] = '\0';
  memcpy(reason, d->reason, 128);
  reason[128] = '\0';
  SET_VECTOR_ELT(res, 5, Rf_mkString(field));
  SET_VECTOR_ELT(res, 6, Rf_mkString(reason));
  UNPROTECT(1);
  return res;
}

/* Arguments: op id, interval (length 2 or 0), x, y, scalars (length 0 to 2), m, out length, work length. */
SEXP rmc_call(SEXP op, SEXP iv, SEXP x, SEXP y, SEXP sc, SEXP m, SEXP nout, SEXP nwork) {
  int id = Rf_asInteger(op);
  R_xlen_t no = (R_xlen_t)Rf_asReal(nout), nw = (R_xlen_t)Rf_asReal(nwork);
  rm_cheb_error_detail d;
  memset(&d, 0, sizeof d);
  rm_cheb_interval interval = {0.0, 0.0};
  if (Rf_xlength(iv) == 2) {
    interval.a = REAL(iv)[0];
    interval.b = REAL(iv)[1];
  }
  double s0 = Rf_xlength(sc) > 0 ? REAL(sc)[0] : 0.0;
  double s1 = Rf_xlength(sc) > 1 ? REAL(sc)[1] : 0.0;
  double *out = make(no), *work = make(nw), value = 0.0;
  size_t count = 0;
  int32_t st = RM_CHEB_UNKNOWN_ERROR;
  int has_value = 0, has_count = 0;

  switch (id) {
  case 0: st = rm_cheb_chebyshev_points_first(buffer(out, no), &d); break;
  case 1: st = rm_cheb_chebyshev_points_second(buffer(out, no), &d); break;
  case 2: st = rm_cheb_barycentric_weights_first(buffer(out, no), &d); break;
  case 3: st = rm_cheb_barycentric_weights_second(buffer(out, no), &d); break;
  case 4: st = rm_cheb_clenshaw_curtis_weights(buffer(out, no), &d); break;
  case 5: st = rm_cheb_fejer_weights(buffer(out, no), &d); break;
  case 10: st = rm_cheb_values_to_coeffs(in_slice(x), buffer(out, no), &d); break;
  case 11: st = rm_cheb_coeffs_to_values(in_slice(x), buffer(out, no), &d); break;
  case 12: st = rm_cheb_values_first_to_coeffs(in_slice(x), buffer(out, no), &d); break;
  case 13: st = rm_cheb_coeffs_to_values_first(in_slice(x), buffer(out, no), &d); break;
  case 14: st = rm_cheb_series_multiply_x(in_slice(x), buffer(out, no), &d); break;
  case 15: st = rm_cheb_series_from_monomial(in_slice(x), buffer(out, no), &d); break;
  case 20: st = rm_cheb_eval_series(in_slice(x), s0, &value, &d); has_value = 1; break;
  case 21: st = rm_cheb_barycentric_eval(in_slice(x), s0, &value, &d); has_value = 1; break;
  case 22: st = rm_cheb_barycentric_eval_first(in_slice(x), s0, &value, &d); has_value = 1; break;
  case 23: st = rm_cheb_barycentric_derivative(in_slice(x), s0, &value, &d); has_value = 1; break;
  case 24: st = rm_cheb_barycentric_derivative_first(in_slice(x), s0, &value, &d); has_value = 1; break;
  case 30: st = rm_cheb_eval_series_on(interval, in_slice(x), s0, &value, &d); has_value = 1; break;
  case 31: st = rm_cheb_derivative_at(interval, in_slice(x), s0, &value, &d); has_value = 1; break;
  case 32: st = rm_cheb_definite_integral(interval, in_slice(x), &value, &d); has_value = 1; break;
  case 33: st = rm_cheb_integral_between(interval, in_slice(x), s0, s1, &value, &d); has_value = 1; break;
  case 40: st = rm_cheb_derivative(interval, in_slice(x), buffer(out, no), &d); break;
  case 41: st = rm_cheb_integral(interval, in_slice(x), buffer(out, no), &d); break;
  case 42: st = rm_cheb_derivative_n(interval, in_slice(x), (size_t)Rf_asReal(m), buffer(out, no), &d); break;
  case 50: st = rm_cheb_series_add(in_slice(x), in_slice(y), buffer(out, no), &d); break;
  case 51: st = rm_cheb_series_multiply(in_slice(x), in_slice(y), buffer(out, no), &d); break;
  case 52: st = rm_cheb_series_to_monomial(in_slice(x), buffer(out, no), buffer(work, nw), &d); break;
  case 53: st = rm_cheb_series_quotient(in_slice(x), in_slice(y), buffer(out, no), buffer(work, nw), &d); break;
  case 54: st = rm_cheb_series_compose(in_slice(x), in_slice(y), buffer(out, no), buffer(work, nw), &d); break;
  case 60:
    st = rm_cheb_roots(interval, in_slice(x), buffer(out, no), buffer(work, nw), &count, &d);
    has_count = 1;
    break;
  case 61: st = rm_cheb_series_extrema(interval, in_slice(x), buffer(out, no), buffer(work, nw), &d); break;
  case 70: {
    /* x holds the n by n matrix in the order of the C library; the matrix is copied, so R data stays unchanged. */
    R_xlen_t n = (R_xlen_t)Rf_asReal(m);
    double *h = make(Rf_xlength(x));
    memcpy(h, REAL(x), (size_t)Rf_xlength(x) * sizeof(double));
    double *im = make(no);
    st = rm_cheb_hessenberg_eigenvalues(buffer(h, Rf_xlength(x)), (size_t)n, buffer(out, no), buffer(im, no), &d);
    if (st == RM_CHEB_OK) {
      SEXP both = PROTECT(Rf_allocVector(REALSXP, 2 * no));
      memcpy(REAL(both), out, (size_t)no * sizeof(double));
      memcpy(REAL(both) + no, im, (size_t)no * sizeof(double));
      SEXP r = named_list(Rf_ScalarInteger(st), both, Rf_ScalarReal(NA_REAL), Rf_ScalarInteger(0), &d);
      UNPROTECT(1);
      return r;
    }
    break;
  }
  default: Rf_error("unknown operation %d", id);
  }

  SEXP o = PROTECT(Rf_allocVector(REALSXP, no));
  if (no > 0) memcpy(REAL(o), out, (size_t)no * sizeof(double));
  SEXP r = named_list(Rf_ScalarInteger(st), o, Rf_ScalarReal(has_value ? value : NA_REAL),
                      Rf_ScalarInteger(has_count ? (int)count : 0), &d);
  UNPROTECT(1);
  return r;
}

SEXP rmc_version(void) { return Rf_mkString(rm_cheb_version()); }

static const R_CallMethodDef call_methods[] = {{"rmc_call", (DL_FUNC)&rmc_call, 8},
                                               {"rmc_version", (DL_FUNC)&rmc_version, 0},
                                               {NULL, NULL, 0}};

void R_init_ricemathcheb(DllInfo *dll) {
  R_registerRoutines(dll, NULL, call_methods, NULL, NULL);
  R_useDynamicSymbols(dll, FALSE);
}
