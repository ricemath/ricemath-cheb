with Ada.Command_Line;
with Ada.Text_IO;
with AUnit;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with AUnit.Test_Suites;
with Ricemath_Cheb; use Ricemath_Cheb;
with Test_Algebra;
with Test_Bary_U;
with Test_Calculus;
with Test_Construct;
with Test_Docs;
with Test_Eigen;
with Test_Fast_Roots;
with Test_Points;
with Test_Remez;
with Test_Transform;

procedure Test_Main is
   package Float_Interval is new Ricemath_Cheb.Interval (Float);
   package Long_Interval is new Ricemath_Cheb.Interval (Long_Float);

   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;

   package Caller is new AUnit.Test_Caller (Fixture);

   procedure Check (Got, Want : String);
   procedure Check_Size (Got, Want : Size_Type; Label : String);
   function Cargo_Version return String;
   procedure Test_Version (T : in out Fixture);
   procedure Test_Texts (T : in out Fixture);
   procedure Test_Constants (T : in out Fixture);
   function Suite return AUnit.Test_Suites.Access_Test_Suite;

   procedure Check_Size (Got, Want : Size_Type; Label : String) is
   begin
      AUnit.Assertions.Assert (Got = Want, Label);
   end Check_Size;

   procedure Check (Got, Want : String) is
   begin
      AUnit.Assertions.Assert
        (Got = Want, "got '" & Got & "', want '" & Want & "'");
   end Check;

   --  The version line of Cargo.toml, read from the repository root.
   function Cargo_Version return String is
      File : Ada.Text_IO.File_Type;
      Key  : constant String := "version = """;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > Key'Length
              and then Line (Line'First .. Line'First + Key'Length - 1) = Key
            then
               Ada.Text_IO.Close (File);
               return Line (Line'First + Key'Length .. Line'Last - 1);
            end if;
         end;
      end loop;
   end Cargo_Version;

   procedure Test_Version (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Check (Version, Cargo_Version);
   end Test_Version;

   procedure Test_Texts (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Check
        (Display
           ((Kind         => Invalid_Input,
             Input_Name   => Name ("x"),
             Input_Reason => Name ("must be finite"))),
         "invalid input x: must be finite");
      Check
        (Display
           ((Kind        => Too_Large,
             Large_Name  => Name ("n"),
             Large_Value => 9,
             Large_Max   => 8)),
         "n = 9 is above the limit 8");
      Check
        (Display
           ((Kind          => Length_Mismatch,
             Mismatch_Name => Name ("coeffs"),
             Expected      => 4,
             Found         => 3)),
         "slice coeffs has length 3, it must have length 4");
      Check
        (Display
           ((Kind        => Slice_Too_Short,
             Short_Name  => Name ("work"),
             Needed      => 4,
             Short_Found => 3)),
         "slice work has length 3, it must have length 4 or more");
      Check
        (Display ((Kind => Empty_Slice, Empty_Name => Name ("out"))),
         "slice out is empty");
      Check
        (Display ((Kind => No_Convergence, Conv_Reason => Name ("qr"))),
         "no convergence: qr");
   end Test_Texts;

   procedure Test_Constants (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Check_Size (Max_Len, 4097, "Max_Len");
      Check_Size (Max_Order, 256, "Max_Order");
      AUnit.Assertions.Assert
        (Float_Interval.Unit.A = -1.0 and then Float_Interval.Unit.B = 1.0,
         "Float unit interval");
      AUnit.Assertions.Assert
        (Long_Interval.Unit.A = -1.0 and then Long_Interval.Unit.B = 1.0,
         "Long_Float unit interval");
   end Test_Constants;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test
        (Caller.Create ("Version equals Cargo.toml", Test_Version'Access));
      Result.Add_Test
        (Caller.Create ("Error texts equal the Rust text", Test_Texts'Access));
      Result.Add_Test
        (Caller.Create
           ("Constants, Float and Long_Float", Test_Constants'Access));
      Result.Add_Test (Test_Algebra.Suite);
      Result.Add_Test (Test_Calculus.Suite);
      Result.Add_Test (Test_Construct.Suite);
      Result.Add_Test (Test_Docs.Suite);
      Result.Add_Test (Test_Eigen.Suite);
      Result.Add_Test (Test_Points.Suite);
      Result.Add_Test (Test_Remez.Suite);
      Result.Add_Test (Test_Transform.Suite);
      Result.Add_Test (Test_Bary_U.Suite);
      Result.Add_Test (Test_Fast_Roots.Suite);
      return Result;
   end Suite;

   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);

   use type AUnit.Status;

   Reporter : AUnit.Reporter.Text.Text_Reporter;
   Result   : AUnit.Status;
begin
   --  A failed test, or an exception that escapes a test, must end the program
   --  with a status other than 0, so that the gate step fails.
   Result := Run (Reporter);
   if Result /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Main;
