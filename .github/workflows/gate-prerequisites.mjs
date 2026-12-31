import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  mkdtempSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";

const tools =
  "c++ cargo cc clang-tidy java javac javadoc cobc cppcheck dotnet g++ gcc go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy prove R Rscript ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc eslint prettier gfortran fpm".split(
    " ",
  );
const targets = [
  "thumbv7em-none-eabihf",
  "wasm32-unknown-unknown",
  "x86_64-pc-windows-gnu",
];
const script = readFileSync(
  new URL("../../tools/gate.sh", import.meta.url),
  "utf8",
);

function checkWorkflowPins(folder) {
  for (const name of readdirSync(folder, { withFileTypes: true })) {
    if (!name.isFile() || !name.name.endsWith(".yml")) continue;
    const lines = readFileSync(join(folder, name.name), "utf8").split("\n");
    for (const [index, line] of lines.entries()) {
      // macos-13 and macos-14 are retired GitHub runners: a job on them never starts.
      if (/\bmacos-1[34]\b/.test(line))
        throw new Error(
          `${name.name}:${index + 1}: retired runner macos-13 or macos-14; use macos-15-intel or macos-15`,
        );
      if (!/^\s*(?:-\s*)?uses:/.test(line)) continue;
      if (
        !/^\s*(?:-\s*)?uses: [\w.-]+\/[\w.-]+(?:\/[\w./-]+)?@[a-fA-F0-9]{40} # \S.*$/.test(
          line,
        )
      ) {
        throw new Error(
          `${name.name}:${index + 1}: workflow action must use a full commit hash and tag comment`,
        );
      }
    }
  }
}

// Checks wheels.yml for the PyPI publish job. Text parse only; throws on the first failure.
function checkWheels(text) {
  const need = (ok, message) => {
    if (!ok) throw new Error(`wheels.yml: ${message}`);
  };
  const on = text.match(/^on:\n([\s\S]*?)^permissions:/m);
  need(on, "missing on: block");
  need(!/"v\*"/.test(on[1]), "a v* tag trigger must not start the wheels");
  need(/tags: \["py-v\*"\]/.test(on[1]), "trigger must be tags py-v*");
  need(/^ {2}workflow_dispatch:$/m.test(on[1]), "workflow_dispatch trigger is required");
  const jobs = text.split(/^(?=  [\w-]+:$)/m);
  const publish = jobs.find((job) => /^ {2}publish:$/m.test(job));
  need(publish, "missing job publish");
  need(/^ {4}needs: wheels$/m.test(publish), "publish must need the build job wheels");
  need(/if: startsWith\(github\.ref, 'refs\/tags\/py-v'\)/.test(publish), "publish must run only on a py-v tag");
  need(/^ {6}name: pypi$/m.test(publish), "publish environment must be pypi");
  need(/^ {6}url: https:\/\/pypi\.org\/p\/pyrmathcheb$/m.test(publish), "publish environment url must be https://pypi.org/p/pyrmathcheb");
  need(/^ {6}id-token: write$/m.test(publish), "publish must have id-token: write");
  const others = jobs.filter((job) => job !== publish).join("");
  need(!/id-token/.test(others), "only the publish job may have id-token");
  need(/python\/pyproject\.toml/.test(publish) && /does not match/.test(publish), "publish needs the version check against the tag");
  need(/^ {6}packages-dir: dist$/m.test(publish) || /packages-dir: dist/.test(publish), "publish must pass packages-dir: dist");
  need(/uses: pypa\/gh-action-pypi-publish@/.test(publish), "publish must use pypa/gh-action-pypi-publish");
  for (const line of text.split("\n").filter((line) => /^\s*(?:-\s*)?uses:/.test(line)))
    need(/uses: [\w.-]+\/[\w.-]+(?:\/[\w./-]+)?@[a-fA-F0-9]{40} # \S/.test(line), `action must be pinned to a full commit hash with a version comment: ${line.trim()}`);
  const wheelJobs = jobs.filter((job) => /^ {2}(?:wheels|freethreaded):$/m.test(job));
  for (const job of wheelJobs) {
    const steps = job.split(/^      - /m);
    const buildSteps = steps.filter((step) => /maturin build/.test(step));
    need(buildSteps.length > 0, "wheel job must build wheels");
    for (const step of buildSteps) {
      need(step.includes("bash tools/python/stage_licences.sh"), "each maturin build step must stage licence files");
      need(step.includes("python3 tools/python/check_wheel_licences.py"), "each maturin build step must check its wheel licences");
    }
  }
}

if (process.argv[2] === "--check-workflows") {
  try {
    checkWorkflowPins(process.argv[3]);
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
} else if (process.argv[2] === "--check-wheels") {
  try {
    checkWheels(readFileSync(process.argv[3], "utf8"));
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
} else {
  await import("./platform-template.test.mjs");

  function runGate({
    missingTool,
    missingTarget,
    rustupFails,
    module,
    component,
    missingPackage,
  } = {}) {
    const root = mkdtempSync(join(tmpdir(), "cheb-gate-"));
    const bin = join(root, "bin");
    mkdirSync(bin);
    for (const name of ["@types/node", "typescript-eslint"]) {
      if (name !== missingPackage)
        mkdirSync(join(root, "js/node_modules", name), { recursive: true });
    }
    mkdirSync(join(root, "tools"));
    writeFileSync(join(root, "tools/gate.sh"), script);
    const stub = (name, body) =>
      writeFileSync(join(bin, name), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
    stub("dirname", 'printf "%s\\n" "${1%/*}"');
    for (const tool of tools) {
      if (tool !== missingTool) stub(tool, "exit 0");
    }
    if (missingTool !== "cargo")
      stub(
        "cargo",
        `
if [[ "$1" = "${component}" && "$2" = --version ]]; then exit 1; fi
if [[ ( "$1" = fmt || "$1" = clippy ) && "$2" = --version ]]; then exit 0; fi
echo 'unexpected cargo invocation' >&2
exit 73`,
      );
    if (missingTool !== "rustup")
      stub(
        "rustup",
        rustupFails
          ? "exit 9"
          : `printf '%s\\n' ${targets.filter((t) => t !== missingTarget).join(" ")}`,
      );
    if (missingTool !== "perl")
      stub("perl", module ? `[[ "$1" != '-M${module}' ]]` : "exit 0");
    try {
      return spawnSync("/bin/bash", [join(root, "tools/gate.sh")], {
        env: { HOME: root, PATH: bin, RICEMATH_JS_TOOLS: join(root, "js") },
        encoding: "utf8",
        timeout: 3000,
      });
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  }

  function failure(result, message) {
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.ok(result.stderr.includes(message), result.stderr);
    assert.doesNotMatch(
      result.stdout + result.stderr,
      /SKIPPED|GATE GREEN|unexpected cargo invocation/,
    );
  }

  test("Given gate prerequisites, when the harness runs, then it stubs every required tool", () => {
    const required = script.match(/^for tool in ([^;]+); do$/m)[1].split(/\s+/);
    const harness = tools.filter((tool) => !["eslint", "prettier"].includes(tool));
    assert.deepEqual([...harness].sort(), [...required].sort());
  });
  test("Given a clean build, when Java tests run, then the C library is built first", () => {
    const build = script.indexOf('step "C library: release build"');
    const java = script.indexOf('step "Java:');
    assert.ok(build >= 0 && java > build, "Java needs the C release library");
    assert.match(script.slice(build, java), /cargo build[^\n]+--release -p ricemath-cheb-capi/);
  });
  for (const tool of tools) {
    test(`Given missing ${tool}, when the gate runs, then it fails before cargo`, () => {
      failure(
        runGate({ missingTool: tool }),
        `required tool ${tool} is not installed`,
      );
    });
  }
  for (const target of targets) {
    test(`Given missing ${target}, when the gate runs, then it fails before cargo`, () => {
      failure(
        runGate({ missingTarget: target }),
        `required Rust target ${target} is not installed (rustup target add ${target})`,
      );
    });
  }
  test("Given rustup fails, when the gate runs, then it reports the list error", () => {
    failure(
      runGate({ rustupFails: true }),
      "cannot list installed Rust targets",
    );
  });
  for (const module of ["FFI::Platypus", "Test2::V0"]) {
    test(`Given missing ${module}, when the gate runs, then it fails`, () => {
      failure(runGate({ module }), `required Perl module ${module} is missing`);
    });
  }
  for (const [component, name] of [
    ["fmt", "rustfmt"],
    ["clippy", "clippy"],
  ]) {
    test(`Given missing ${name}, when the gate runs, then it fails`, () => {
      failure(
        runGate({ component }),
        `required Rust component ${name} is not installed`,
      );
    });
  }
  for (const name of ["@types/node", "typescript-eslint"]) {
    test(`Given missing ${name}, when the gate runs, then it fails`, () => {
      failure(
        runGate({ missingPackage: name }),
        `required JavaScript package ${name} is not installed`,
      );
    });
  }
  const setup = readFileSync(
    new URL("./gate-setup.sh", import.meta.url),
    "utf8",
  );
  // The tools come from the shared gate image: the setup must install none of them.
  const toolInstallers =
    /apt-get|apt install|pip (?:3 )?install|pip install|python3 -m pip|npm install|npm i |go install|cargo install|rustup (?:target|component) add|sudo\b/;
  test("Given gate-setup.sh, when read, then it installs no tool", () => {
    assert.doesNotMatch(setup, toolInstallers);
  });
  test("Given the install check, when a tool install line is present, then it is caught", () => {
    assert.match("sudo apt-get install -y wine", toolInstallers);
    assert.match("go install honnef.co/go/tools/cmd/staticcheck@v0.8.2", toolInstallers);
    assert.match("npm install --global typescript@5.9.3", toolInstallers);
  });
  test("Given the gate script, when read, then it uses maturin", () => {
    assert.match(script, /maturin build/);
  });
  test("Given every tracked Cargo.lock, when the setup is read, then it fetches each", () => {
    assert.match(setup, /git ls-files '\*Cargo\.lock'/);
    assert.match(setup, /cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"/);
  });
  test("Given the gate job, when read, then it runs in the shared gate image by digest", () => {
    const ci = readFileSync(new URL("./ci.yml", import.meta.url), "utf8");
    assert.match(
      ci,
      /^    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[a-f0-9]{64}\n/m,
    );
    assert.match(
      ci,
      /image: ghcr\.io\/ricemath\/ricemath-gate@sha256:5557d1f9c22cd1d53578b69a0788a82005e1a154366be87cf82aa0eedaad706c\n/,
    );
  });
  test("Given the gate checkout, when read, then it has full history", () => {
    const ci = readFileSync(new URL("./ci.yml", import.meta.url), "utf8");
    assert.match(ci, /uses: actions\/checkout@[a-f0-9]{40} # v7\.0\.1\n\s+with:\n\s+fetch-depth: 0\n/);
  });
  test("Given the gate job, when read, then safe.directory is set for the workspace", () => {
    const ci = readFileSync(new URL("./ci.yml", import.meta.url), "utf8");
    assert.match(
      ci,
      /run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"\n/,
    );
  });
  test("Given the gate steps, when read, then only repository files can be skipped", () => {
    const skips = script
      .split("\n")
      .filter((line) => line.includes("SKIPPED:"));
    assert.equal(skips.length, 4);
    for (const line of skips)
      assert.match(
        line,
        /SKIPPED: (gnatprove|excel\/(manifest\.xml|tools\/addin\.mjs) is not present)/,
      );
    assert.doesNotMatch(script, /SKIPPED: (gprbuild|aunit)/);
  });
  test("Given the Excel lint configuration, when the gate is read, then it runs ESLint with that file", () => {
    assert.match(
      script,
      /^eslint --config excel\/eslint\.config\.mjs --max-warnings 0 excel\/src excel\/tests$/m,
    );
  });
  test("Given the Ada AUnit step, when the gate runs without gprbuild or AUnit, then the step fails and names the tool", () => {
    assert.match(script, /require_tool gprbuild/);
    assert.match(script, /required Ada library AUnit is not found/);
    assert.match(script, /GPR_PROJECT_PATH="\$\{GPR_PROJECT_PATH:\+\$GPR_PROJECT_PATH:\}\/usr\/share\/gpr:\/usr\/local\/share\/gpr:\$HOME\/\.local\/share\/gpr"/);
    assert.doesNotMatch(
      script,
      /\bhave(?:_go)?\(\)|xll_ready|CGO_ENABLED=0 go test/,
    );
  });
  test("Given release CI, when read, then the template platform jobs run", () => {
    const workflow = readFileSync(new URL("./release-ci.yml", import.meta.url), "utf8");
    for (const job of ["native", "musl", "emulated"])
      assert.ok(workflow.includes(`\n  ${job}:`), job);
    assert.match(workflow, /tags: \['v\*'\]/);
    assert.match(workflow, /workflow_dispatch:/);
    assert.match(workflow, /cargo test --release --locked --workspace --exclude "\$LIB_CRATE" --lib/);
    const job = (name) => workflow.split(`\n  ${name}:`)[1].split(/\n  [a-z]+:\n/)[0];
    for (const name of ["native", "musl", "emulated"]) {
      const text = job(name);
      assert.match(text, /cargo package --no-verify --allow-dirty --locked/, name);
      assert.match(text, /tar -xzf/, name);
      assert.match(text, /"\$LIB_CRATE"-\*/, name);
    }
    assert.match(job("native"), /-ne 1 \]\s*\|\|\s*\[ ! -f "\$\{crates\[0\]\}" \]/, "native");
    assert.match(job("musl"), /set -- "\$\{CARGO_TARGET_DIR:-target\}"\/package\/"\$LIB_CRATE"-\*\.crate/, "musl");
    assert.match(job("musl"), /"\$#" -ne 1 \] \|\| \[ ! -f "\$1" \]/, "musl");
    assert.doesNotMatch(job("musl"), /crates=\(/, "musl");
    assert.match(job("native"), /if \[ "\$RUNNER_OS" = Windows \]; then pkg_dir="\$\(cygpath -u "\$pkg_dir"\)"; fi/);
    assert.match(job("musl"), /\$\{CARGO_TARGET_DIR:-target\}"\/package\//);
    assert.match(job("emulated"), /cross test --release --target/);
    assert.match(job("emulated"), /CROSS_CONFIG="\$GITHUB_WORKSPACE\/\.github\/cross\.toml"/);
    // The Alpine job runs its script with sh, so the script must parse as POSIX sh (no bash arrays).
    const alpine = job("musl");
    const opener = "sh -eu -c '";
    const begin = alpine.indexOf(opener);
    assert.notEqual(begin, -1, "musl: Alpine script not found");
    const end = alpine.indexOf("\n            '", begin);
    assert.notEqual(end, -1, "musl: Alpine script end not found");
    const alpineScript = alpine.slice(begin + opener.length, end);
    assert.doesNotMatch(alpineScript, /\bcrates=\(/, "musl: bash array in Alpine script");
    const alpineDir = mkdtempSync(join(tmpdir(), "alpine-sh-"));
    try {
      const alpineFile = join(alpineDir, "alpine.sh");
      writeFileSync(alpineFile, alpineScript);
      const parsed = spawnSync("sh", ["-n", alpineFile], { encoding: "utf8" });
      assert.equal(parsed.status, 0, `musl: sh -n failed: ${parsed.stderr}`);
    } finally {
      rmSync(alpineDir, { recursive: true, force: true });
    }
    checkWorkflowPins(resolve(".github/workflows"));
  });
  test("Given the gate targets, when toolchain settings are read, then the repository declares them", () => {
    const toolchain = readFileSync(
      new URL("../../rust-toolchain.toml", import.meta.url),
      "utf8",
    );
    const localTargets = toolchain.match(/targets = \[([^\]]+)\]/)?.[1];
    assert.ok(localTargets, "repository toolchain must declare gate targets");
    for (const target of targets) {
      assert.ok(localTargets.includes(`"${target}"`), `local target ${target}`);
    }
  });
  test("Given push and pull request CI, when read, then the image gate runs the setup and tests before the gate", () => {
    const workflow = readFileSync(new URL("./ci.yml", import.meta.url), "utf8");
    assert.match(workflow, /^name: gate$/m);
    assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\n/m);
    assert.match(workflow, /permissions:\n  contents: read\n/);
    assert.match(workflow, /jobs:\n  gate:\n    runs-on: ubuntu-24\.04\n/);
    assert.match(
      workflow,
      /container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[a-f0-9]{64}\n    steps:\n      - uses: actions\/checkout@[a-f0-9]{40} # v7\.0\.1\n        with:\n          fetch-depth: 0\n      - run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"\n      - run: bash \.github\/workflows\/gate-setup\.sh\n\s+- run: node --test \.github\/workflows\/gate-prerequisites\.mjs\n\s+- run: nice -n 10 tools\/gate\.sh\n$/,
    );
    assert.doesNotMatch(workflow, /setup-node|setup-go|rust-toolchain|apt-get/);
    checkWorkflowPins(resolve(".github/workflows"));
  });

  const citation = readFileSync(
    new URL("../../CITATION.cff", import.meta.url),
    "utf8",
  );
  for (const [label, change, status] of [
    ["real files", () => {}, 0],
    [
      "Zenodo doi",
      (z) => {
        z.doi = "filled";
      },
      1,
    ],
    [
      "Zenodo date",
      (z) => {
        z.publication_date = "filled";
      },
      1,
    ],
    [
      "creator orcid",
      (z) => {
        z.creators.push({ name: "Rice, Kevin J.", orcid: "filled" });
      },
      1,
    ],
    [
      "title mismatch",
      (z) => {
        z.title = "other";
      },
      1,
    ],
    [
      "Zenodo license",
      (z) => {
        z.license = "other";
      },
      1,
    ],
    ["CFF doi", () => 'doi: "filled"\n', 1],
    ["CFF date", () => 'date-released: "filled"\n', 1],
    ["CFF orcid", () => '    orcid: "filled"\n', 1],
    [
      "empty CFF owner fields",
      () => 'doi: ""\ndate-released: ""\n    orcid: ""\n',
      0,
    ],
    ["CFF version", () => citation.replace("1.2.0", "1.1.0"), 1],
    [
      "CFF license",
      () =>
        citation.replace('license: "MIT OR Apache-2.0"', 'license: "other"'),
      1,
    ],
    ["invalid JSON", () => {}, 1],
  ]) {
    test(`Given ${label}, when the release file step runs, then status is ${status}`, () => {
      const checker = script.match(
        /step "release files: CITATION\.cff and \.zenodo\.json"\npython3 -I - <<'PY'\n([\s\S]*?)\nPY\n/,
      );
      assert.ok(checker, "gate must contain the release file step");
      const zenodo = JSON.parse(
        readFileSync(new URL("../../.zenodo.json", import.meta.url), "utf8"),
      );
      const changed = change(zenodo);
      const folder = mkdtempSync(join(tmpdir(), "cheb-release-"));
      try {
        writeFileSync(
          join(folder, "CITATION.cff"),
          changed?.startsWith("cff-version:")
            ? changed
            : citation + (changed ?? ""),
        );
        writeFileSync(
          join(folder, ".zenodo.json"),
          label === "invalid JSON" ? "{" : JSON.stringify(zenodo),
        );
        const result = spawnSync("python3", ["-I", "-"], {
          cwd: folder,
          input: checker[1],
          encoding: "utf8",
          timeout: 3000,
        });
        assert.equal(result.status, status, result.stdout + result.stderr);
      } finally {
        rmSync(folder, { recursive: true, force: true });
      }
    });
  }
  for (const [label, content, status] of [
    ["unpinned", "      - uses: actions/checkout@v4", 1],
    [
      "pinned",
      "      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
      0,
    ],
    ["no workflow", null, 0],
  ]) {
    test(`Given ${label} workflow, when the pin check runs, then status is ${status}`, () => {
      const folder = mkdtempSync(join(tmpdir(), "cheb-workflow-"));
      try {
        if (content !== null)
          writeFileSync(join(folder, "test.yml"), `${content}\n`);
        const result = spawnSync(
          process.execPath,
          [
            resolve(".github/workflows/gate-prerequisites.mjs"),
            "--check-workflows",
            folder,
          ],
          { encoding: "utf8", timeout: 3000 },
        );
        assert.equal(result.status, status, result.stderr);
        if (status) assert.match(result.stderr, /full commit hash/);
      } finally {
        rmSync(folder, { recursive: true, force: true });
      }
    });
  }
  const packageStep = () => {
    const checker = script.match(
      /step "crates\.io package: file list and size"\npython3 -I - <<'PY'\n([\s\S]*?)\nPY\n/,
    );
    assert.ok(checker, "gate must contain the crates.io package step");
    return checker[1];
  };
  const repoList = () => {
    const listed = spawnSync(
      "cargo",
      ["package", "--list", "--allow-dirty", "--offline"],
      { encoding: "utf8", timeout: 20000 },
    );
    assert.equal(listed.status, 0, listed.stderr);
    return listed.stdout.split("\n").filter(Boolean);
  };
  for (const [label, change, status, message] of [
    ["the list of this repository", (list) => list, 0, /files, archive \d+ bytes/],
    [
      "an extra path tools/gate.sh",
      (list) => [...list, "tools/gate.sh"],
      1,
      /not allowed.*tools\/gate\.sh/,
    ],
    [
      "a list without LICENSE-MIT",
      (list) => list.filter((path) => path !== "LICENSE-MIT"),
      1,
      /missing.*LICENSE-MIT/,
    ],
    ["a cargo that exits 1", null, 1, /cargo package --list failed/],
  ]) {
    test(`Given ${label}, when the crates.io package step runs, then status is ${status}`, () => {
      const folder = mkdtempSync(join(tmpdir(), "cheb-package-"));
      try {
        mkdirSync(join(folder, "bin"));
        const stub =
          change === null
            ? "#!/bin/sh\nexit 1\n"
            : `#!/bin/sh\ncat <<'LIST'\n${change(repoList()).join("\n")}\nLIST\n`;
        writeFileSync(join(folder, "bin/cargo"), stub, { mode: 0o755 });
        const result = spawnSync("python3", ["-I", "-"], {
          cwd: folder,
          input: packageStep(),
          encoding: "utf8",
          timeout: 20000,
          env: { ...process.env, PATH: `${join(folder, "bin")}:${process.env.PATH}` },
        });
        assert.equal(result.status, status, result.stdout + result.stderr);
        assert.match(result.stdout + result.stderr, message);
      } finally {
        rmSync(folder, { recursive: true, force: true });
      }
    });
  }
  const checkRelease = (text) => {
    const need = (ok, msg) => assert.ok(ok, msg);
    need(/^name: release$/m.test(text), "name");
    need(/^on:\n {2}push:\n {4}tags: \["v\*"\]\n {2}workflow_dispatch:\n\npermissions:\n {2}contents: read\n/m.test(text), "tag push and manual start, contents: read");
    need(!/pull_request|schedule|branches/.test(text), "no other trigger");
    need(!/secrets\./.test(text), "no secrets. reference");
    need(!/crates-io-auth-action@(?!3268eb413133e2960fa4ae0e963ca76380c54cd9 )/.test(text), "only the pinned crates.io auth action");
    const [check, publish] = text.split(/^ {2}publish-crate:$/m);
    need(publish, "job publish-crate");
    need(!/id-token/.test(check), "no id-token in check");
    need(!/tools\/gate\.sh/.test(check), "check does not run tools/gate.sh");
    need(/cargo test --workspace --locked --release/.test(check), "check runs cargo test");
    need(/test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/.test(check), "tag check");
    need(/^ {4}needs: check$/m.test(publish), "needs: check");
    need(/^ {4}if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m.test(publish), "runs only for a v tag");
    need(/^ {4}environment: crates-io$/m.test(publish), "environment crates-io");
    need(/^ {6}id-token: write$/m.test(publish), "id-token: write in publish-crate");
    need(/id: exists/.test(publish) && /index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}/.test(publish) && /^ {2}LIB_CRATE_INDEX_PATH: ri\/ce\/ricemath-cheb$/m.test(text), "version-exists step");
    const step = publish.split(/^ {6}- /m).find((x) => /^run: cargo publish --locked$/m.test(x));
    need(step, "cargo publish step");
    need(/^ {8}if: steps\.exists\.outputs\.found == 'false'$/m.test(step), "found == 'false' condition");
    need(/^ {8}env:\n {10}CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/m.test(step), "token from steps.auth in publish step");
    need(publish.split("CARGO_REGISTRY_TOKEN").length === 2, "CARGO_REGISTRY_TOKEN exactly once");
    for (const line of text.split("\n").filter((line) => /^\s*(?:-\s*)?uses:/.test(line)))
      need(/@[a-f0-9]{40} # \S/.test(line), "pinned action");
  };
  const releaseText = () =>
    readFileSync(new URL("./release.yml", import.meta.url), "utf8");
  test("Given release.yml, when read, then it publishes with trusted publishing and no stored token", () => {
    checkRelease(releaseText());
  });
  test("Given a stored token at job level or in a second step, when the check runs, then it fails", () => {
    const text = releaseText();
    const job = text.replace(
      "    environment: crates-io\n",
      "    environment: crates-io\n    env:\n      CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n",
    );
    assert.notEqual(job, text);
    assert.throws(() => checkRelease(job));
    const second = text + "      - run: echo\n        env:\n          T: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n";
    assert.throws(() => checkRelease(second));
  });
  test("Given id-token: write in the check job, when the check runs, then it fails", () => {
    const text = releaseText();
    const moved = text.replace("    runs-on: ubuntu-24.04\n    steps:\n", "    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n    steps:\n");
    assert.notEqual(moved, text);
    assert.throws(() => checkRelease(moved));
  });
  test("Given the environment removed from publish-crate, when the check runs, then it fails", () => {
    const text = releaseText();
    const noEnv = text.replace("    environment: crates-io\n", "");
    assert.notEqual(noEnv, text);
    assert.throws(() => checkRelease(noEnv));
  });
  test("Given tools/gate.sh in the check job, when the check runs, then it fails", () => {
    const text = releaseText();
    const gated = text.replace("      - run: cargo fetch --locked\n", "      - run: nice -n 10 tools/gate.sh\n      - run: cargo fetch --locked\n");
    assert.notEqual(gated, text);
    assert.throws(() => checkRelease(gated));
  });
  test("Given the head, when wheels.yml is read, then it passes the PyPI publish check", () => {
    checkWheels(
      readFileSync(new URL("./wheels.yml", import.meta.url), "utf8"),
    );
  });
  test("Given each wheel build, when licence calls are removed, then the workflow check rejects it", () => {
    const text = readFileSync(new URL("./wheels.yml", import.meta.url), "utf8");
    checkWheels(text);
    const withoutStage = text.replace("bash tools/python/stage_licences.sh", "bash tools/python/other.sh");
    assert.throws(() => checkWheels(withoutStage), /must stage licence files/);
    const withoutCheck = text.replace("python3 tools/python/check_wheel_licences.py", "python3 tools/python/other.py");
    assert.throws(() => checkWheels(withoutCheck), /must check its wheel licences/);
  });
  test("Given a wheels.yml without the publish job, when the check runs, then it fails", () => {
    const text = readFileSync(new URL("./wheels.yml", import.meta.url), "utf8");
    const cut = text.split(/^  publish:$/m)[0];
    assert.throws(() => checkWheels(cut), /missing job publish/);
  });
  test("Given a wheels.yml with an unpinned action, when the check runs, then it fails", () => {
    const text = readFileSync(new URL("./wheels.yml", import.meta.url), "utf8");
    const bad = text.replace(
      "pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3",
      "pypa/gh-action-pypi-publish@v1.14.3",
    );
    assert.throws(() => checkWheels(bad), /full commit hash/);
  });
  test("Given id-token in a build job, when the check runs, then it fails", () => {
    const text = readFileSync(new URL("./wheels.yml", import.meta.url), "utf8");
    const bad = text.replace(
      "  wheels:\n    name:",
      "  wheels:\n    permissions:\n      id-token: write\n    name:",
    );
    assert.throws(() => checkWheels(bad), /only the publish job may have id-token/);
  });
  test("Given a workflow file that names macos-13 or macos-14, when the gate runs, then it fails", () => {
    const dir = mkdtempSync(join(tmpdir(), "wf-runner-"));
    try {
      writeFileSync(join(dir, "bad.yml"), "jobs:\n  b:\n    runs-on: macos-14\n");
      const result = spawnSync(process.execPath, [new URL(import.meta.url).pathname, "--check-workflows", dir], { encoding: "utf8" });
      assert.equal(result.status, 1);
      assert.match(result.stderr, /retired runner macos-13 or macos-14/);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
  test("Given a v* tag trigger, when the check runs, then it fails", () => {
    const text = readFileSync(new URL("./wheels.yml", import.meta.url), "utf8");
    const bad = text.replace('tags: ["py-v*"]', 'tags: ["py-v*", "v*"]');
    assert.throws(() => checkWheels(bad), /v\* tag trigger/);
  });
}
