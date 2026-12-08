# Releasing pyrmathcheb to PyPI

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them to PyPI when a
`py-v*` tag is pushed. It uses PyPI trusted publishing: there is no token and no secret.

## One-time setup: the trusted publisher

On PyPI, add a trusted publisher for the project `pyrmathcheb` before the first release, with these fields:

- PyPI project: `pyrmathcheb`
- Owner: `ricemath`
- Repository: `ricemath-cheb`
- Workflow: `wheels.yml`
- Environment: `pypi`

## Release steps

1. Bump `version` in `python/pyproject.toml` (the tag must equal this version).
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.1`.

The `publish` job checks that the tag matches `python/pyproject.toml`, that every file in `dist`
is a `pyrmathcheb-` distribution, and then uploads with `pypa/gh-action-pypi-publish`.
A `v*` tag (the Rust release) does not start this workflow.
