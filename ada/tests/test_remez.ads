with AUnit.Test_Suites;

--  Replay of tests/data/remez.tsv with the checks of tests/remez.rs, and the invalid inputs
--  of Ricemath_Cheb.Remez, for Long_Float.

package Test_Remez is
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
end Test_Remez;
