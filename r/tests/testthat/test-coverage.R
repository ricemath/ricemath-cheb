# Every function of the C header must be in this package, or be named here with a reason.
header_path <- function() {
  dir <- normalizePath(getwd())
  for (i in 1:8) {
    p <- file.path(dir, "capi", "include", "ricemath_cheb.h")
    if (file.exists(p)) return(p)
    dir <- dirname(dir)
  }
  NULL
}

# Function name in C (without the prefix) -> reason it has no R function.
exceptions <- c(
  eval_series_batch = "the other languages get the batch calls with a later task",
  eval_series_on_batch = "the other languages get the batch calls with a later task",

  coeffs_to_values_fast = "same numbers as coeffs_to_values; R builds the work buffer inside the call",
  coeffs_to_values_first_fast = "same numbers as coeffs_to_values_first; R builds the work buffer inside the call",
  values_to_coeffs_fast = "same numbers as values_to_coeffs; R builds the work buffer inside the call",
  values_first_to_coeffs_fast = "same numbers as values_first_to_coeffs; R builds the work buffer inside the call",
  fast_work_len = "only sizes the work buffer of the fast functions; R sizes it inside the call",
  error_kind = "R gives status and status_name in the error condition",
  error_kind_name = "R gives status and status_name in the error condition",
  status_name = "R puts the name in the error condition",
  version = "R name is cheb_version"
)
renamed <- c(version = "cheb_version")

test_that("Given the C header, when the package is read, then each C function is in the package or has a reason", {
  path <- header_path()
  if (is.null(path)) skip("C header not found")
  txt <- paste(readLines(path), collapse = "\n")
  names <- unique(regmatches(txt, gregexpr("rm_cheb_[a-z0-9_]+\\(", txt))[[1]])
  names <- sub("\\($", "", sub("^rm_cheb_", "", names))
  names <- names[!grepl("_f32$", names)]  # R has double numbers only
  # The forms of this language come with its own task.
  names <- names[!grepl("_(ratio|i64)$", names) | !sub("_(ratio|i64)$", "", names) %in% names]
  expect_gt(length(names), 40)
  missing <- character()
  for (n in names) {
    if (n %in% names(exceptions)) next
    fn <- if (n %in% names(renamed)) renamed[[n]] else n
    if (!exists(fn, envir = asNamespace("ricemathcheb"), inherits = FALSE)) missing <- c(missing, n)
  }
  expect_equal(missing, character(), info = paste("not in R:", paste(missing, collapse = ", ")))
  expect_true(all(nzchar(exceptions)))
})
