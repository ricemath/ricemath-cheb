with AUnit.Test_Suites;

--  Replay of tests/fixtures/calculus*.tsv, eval*.tsv, tests/data/calculus2*.tsv and
--  tests/data/quad_weights*.tsv, and ports of the Rust tests of src/calculus.rs and
--  src/clenshaw.rs, for Float and Long_Float.

package Test_Calculus is
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
end Test_Calculus;
