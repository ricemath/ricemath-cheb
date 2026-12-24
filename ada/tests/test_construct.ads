with AUnit.Test_Suites;

--  Replay of tests/data/quotient_compose*.tsv (series_quotient, series_compose) and the
--  Rust test amplitude_phase_flags_zero_within_uncertainty (tests/uncertainty.rs),
--  for Float and Long_Float.

package Test_Construct is
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
end Test_Construct;
