with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Suites;
with Ricemath_Cheb_Suite;

procedure Test_Main is
   function Suite return AUnit.Test_Suites.Access_Test_Suite
   is (Ricemath_Cheb_Suite.Suite);

   procedure Run is new AUnit.Run.Test_Runner (Suite);

   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Run (Reporter);
end Test_Main;
