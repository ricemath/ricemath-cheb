with AUnit.Test_Suites;

--  Tests of docs/ada.md: the example, and one entry for each public routine.
package Test_Docs is
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
end Test_Docs;
