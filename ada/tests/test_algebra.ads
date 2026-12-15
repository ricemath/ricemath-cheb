with AUnit.Test_Suites;

--  Replay of tests/fixtures/algebra*.tsv and tests/data/monomial*.tsv, and ports of the
--  Rust tests of src/algebra.rs, for Float and Long_Float.

package Test_Algebra is
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
end Test_Algebra;
