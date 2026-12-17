# Find the fixture folder of the repository. The tests skip when the package is used outside the repository.
fixture_path <- function(name) {
  dir <- normalizePath(getwd())
  for (i in 1:8) {
    candidate <- file.path(dir, "tests", "fixtures", name)
    if (file.exists(candidate)) return(candidate)
    dir <- dirname(dir)
  }
  NULL
}

read_fixture <- function(name) {
  path <- fixture_path(name)
  if (is.null(path)) skip("repository fixtures not found")
  lines <- readLines(path)
  lines <- lines[!startsWith(lines, "#")]
  utils::read.delim(text = lines, colClasses = "character", quote = "", check.names = FALSE)
}

split_numbers <- function(text) as.numeric(strsplit(text, ",", fixed = TRUE)[[1]])
