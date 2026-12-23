# Milestone CHEB-MS-RELEASE-85651b04: Release: the next version

- CHEB-CPAN-LOADER-PICKS-ITS-LIBRARY-FROM-ALIEN | cheb: the Perl loader takes its own library from Alien::RiceMath, and the dist requires it | 0ff9806e027889460018028eaf9b930ba324f214
- CHEB-CSHARP-1-BINDING-TESTS-AND-PAGE | cheb: C# binding in csharp/ over the C library, with replay tests and the user page | c21a8b33b505f80696f4a016b6f32fc786986e9a
  - CHEB-JAVA-2-JAR-WITH-LIBRARIES-AND-MAVEN-WORKFLOW | cheb: Java jar with the C library for each platform, and the Maven Central workflow | 5651e62a9401c2ffa7038deada69d4913d4d3e56
    - CHEB-JAVA-1-BINDING-TESTS-AND-PAGE | cheb: Java binding in java/ over the C library, with replay tests and the user page | 31f34f7311eb2bb5c249a4694bcf1a70696669b5
    - CHEB-PLATFORM-TEMPLATE | ricemath-cheb: own platform workflows for Linux, macOS, Windows (Intel and ARM) and Python wheels, from the template | e3b4769016a5c1ec75e782c3be945cebe410651d
- CHEB-CSHARP-2-NUGET-PACKAGE-AND-WORKFLOW | cheb: NuGet package with the C library for each platform, and its publish workflow | 39349edc39d5c673edf83203a847d4b8ac56e5ad
- CHEB-FFT-BINDINGS-WITH-UNCERTAINTY | cheb: the new transforms and the uncertainty parameters in C, JavaScript, Python and Go | 047cdf6b1ed90ca4e70189ac9fb31a27ab983a00
  - CHEB-FFT-FAST-TRANSFORMS-AND-LARGE-SIZES | cheb: values and coefficients by fast cosine transforms, sizes above 4097, and uncertainties of the coefficients | none (closed without a recorded merge)
    - CHEB-FFT-FAST-TRANSFORMS-AND-LARGE-SIZES-1 | cheb: fast cosine transforms in Rust (kept) and their Go ports, tests and docs | 8dd99feb22ca0108d20783369283d40ca01a3ed1
    - CHEB-FFT-FAST-TRANSFORMS-AND-LARGE-SIZES-2 | cheb: uncertainty (_u) forms of the transforms and of series evaluation, in Rust and Go | 39dfe5c879440a65067bbb2374b01bb7d080437e
    - CHEB-FFT-FAST-TRANSFORMS-AND-LARGE-SIZES-3 | cheb: final integration of fast transforms and uncertainties, crossover length, PLAN.md and gate green | d344137e3423972c0b56bdb09581b308f507f741
- CHEB-FFT-UNCERTAINTY-IN-THE-EXCEL-LAMBDA-PACKAGE | cheb: the fast transforms and the functions with uncertainty in the Excel LAMBDA package | eda7e17ef7587c0a1f6218c62b0ea1fb8c0ce572
