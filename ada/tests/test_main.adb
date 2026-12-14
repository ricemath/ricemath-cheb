with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with AUnit.Test_Suites;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ricemath_Cheb; use Ricemath_Cheb;
with Ricemath_Cheb.Fixture;

procedure Test_Main is
   package Tsv renames Ricemath_Cheb.Fixture;
   subtype Fixture_Table is Tsv.Table;

   package Float_Interval is new Ricemath_Cheb.Interval (Float);
   package Long_Interval is new Ricemath_Cheb.Interval (Long_Float);

   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;

   package Caller is new AUnit.Test_Caller (Fixture);

   procedure Check (Got, Want : String) is
   begin
      AUnit.Assertions.Assert (Got = Want, "got '" & Got & "', want '" & Want & "'");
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
      Check (Display ((Kind => Invalid_Input, Input_Name => Name ("x"),
                       Input_Reason => Name ("must be finite"))),
             "invalid input x: must be finite");
      Check (Display ((Kind => Too_Large, Large_Name => Name ("n"),
                       Large_Value => 9, Large_Max => 8)),
             "n = 9 is above the limit 8");
      Check (Display ((Kind => Length_Mismatch, Mismatch_Name => Name ("coeffs"),
                       Expected => 4, Found => 3)),
             "slice coeffs has length 3, it must have length 4");
      Check (Display ((Kind => Slice_Too_Short, Short_Name => Name ("work"),
                       Needed => 4, Short_Found => 3)),
             "slice work has length 3, it must have length 4 or more");
      Check (Display ((Kind => Empty_Slice, Empty_Name => Name ("out"))),
             "slice out is empty");
      Check (Display ((Kind => No_Convergence, Conv_Reason => Name ("qr"))),
             "no convergence: qr");
   end Test_Texts;

   procedure Test_Constants (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      AUnit.Assertions.Assert (Max_Len = 4097, "Max_Len");
      AUnit.Assertions.Assert (Max_Order = 256, "Max_Order");
      AUnit.Assertions.Assert
        (Float_Interval.Unit.A = -1.0 and then Float_Interval.Unit.B = 1.0,
         "Float unit interval");
      AUnit.Assertions.Assert
        (Long_Interval.Unit.A = -1.0 and then Long_Interval.Unit.B = 1.0,
         "Long_Float unit interval");
   end Test_Constants;

   --  The row counts of go/cheb_test.go (TestFixtureTables): f64, then f32.
   type Count_Case is record
      Base   : String (1 .. 8);
      Rows64 : Natural;
      Rows32 : Natural;
      Cols   : Natural;
   end record;

   Counts : constant array (1 .. 9) of Count_Case :=
     [("adaptive", 22, 19, 12), ("algebra ", 28, 28, 8), ("calculus", 108, 108, 8),
      ("coeffs  ", 64, 64, 14), ("eigen   ", 18, 18, 7), ("eval    ", 728, 728, 10),
      ("interp  ", 200, 200, 9), ("points  ", 13004, 13004, 6), ("roots   ", 15, 15, 10)];

   procedure Test_Row_Counts (T : in out Fixture) is
      pragma Unreferenced (T);
      use Ada.Strings.Unbounded;
      Tab   : Fixture_Table;
      Msg   : Unbounded_String;
   begin
      for C of Counts loop
         for V in 1 .. 2 loop
            declare
               Base : constant String :=
                 (if C.Base (C.Base'Last) = ' ' then
                    C.Base (1 .. Ada.Strings.Fixed.Index (C.Base, " ") - 1)
                  else C.Base);
               Path : constant String :=
                 "tests/fixtures/" & Base & (if V = 2 then "_f32" else "") & ".tsv";
               Want : constant Natural := (if V = 2 then C.Rows32 else C.Rows64);
            begin
               AUnit.Assertions.Assert (Tsv.Read (Path, Tab, Msg), To_String (Msg));
               AUnit.Assertions.Assert
                 (Natural (Tab.Rows.Length) = Want and then Natural (Tab.Columns.Length) = C.Cols,
                  Path & ": wrong row count" & Natural'Image (Natural (Tab.Rows.Length)));
               AUnit.Assertions.Assert
                 (Tsv.Col (Tab, "k") in 1 .. C.Cols or else Base = "adaptive",
                  Path & ": column k");
               AUnit.Assertions.Assert (Tsv.Col (Tab, "absent") = 0, "absent column");
            end;
         end loop;
      end loop;
   end Test_Row_Counts;

   procedure Test_Reader_Edges (T : in out Fixture) is
      pragma Unreferenced (T);
      use Ada.Strings.Unbounded;
      Tab : Fixture_Table;
      Msg : Unbounded_String;
      Tab_C : constant Character := Character'Val (9);
      V   : Long_Float;
      Ok  : Boolean;
   begin
      --  A bad row names the line.
      AUnit.Assertions.Assert
        (not Tsv.Parse ("# c" & ASCII.LF & "a" & Tab_C & "b" & ASCII.LF & "1" & ASCII.LF,
                            "t.tsv", Tab, Msg),
         "short row accepted");
      Check (To_String (Msg), "t.tsv:3: got 1 fields, want 2");
      AUnit.Assertions.Assert
        (not Tsv.Parse ("a" & Tab_C & "b" & ASCII.LF & "1" & Tab_C & "2" & Tab_C & "3",
                            "t.tsv", Tab, Msg),
         "long row accepted");
      Check (To_String (Msg), "t.tsv:2: got 3 fields, want 2");
      AUnit.Assertions.Assert
        (not Tsv.Parse ("# only a comment" & ASCII.LF, "t.tsv", Tab, Msg), "no header");
      AUnit.Assertions.Assert (not Tsv.Parse ("", "t.tsv", Tab, Msg), "empty text");
      AUnit.Assertions.Assert (not Tsv.Read ("tests/fixtures/missing.tsv", Tab, Msg), "missing");
      --  Comments, CR and a final line with no newline.
      AUnit.Assertions.Assert
        (Tsv.Parse ("# c" & ASCII.CR & ASCII.LF & "a" & Tab_C & "b" & ASCII.CR & ASCII.LF
                        & "# d" & ASCII.CR & ASCII.LF & "1" & Tab_C & "2",
                        "t.tsv", Tab, Msg)
         and then Natural (Tab.Rows.Length) = 1 and then Tsv.Col (Tab, "b") = 2,
         "comments, CR or final line");
      --  Numbers: NaN, infinities, decimals and bad text.
      Tsv.Number ("nan", V, Ok);
      AUnit.Assertions.Assert (Ok and then V /= V, "nan");
      Tsv.Number ("-inf", V, Ok);
      AUnit.Assertions.Assert (Ok and then V < -Long_Float'Last, "-inf");
      Tsv.Number ("inf", V, Ok);
      AUnit.Assertions.Assert (Ok and then V > Long_Float'Last, "inf");
      Tsv.Number ("1e-05", V, Ok);
      AUnit.Assertions.Assert (Ok and then V = 1.0E-05, "1e-05");
      Tsv.Number ("x", V, Ok);
      AUnit.Assertions.Assert (not Ok, "bad number");
      AUnit.Assertions.Assert (Tsv.Is_Absent ("-"), "dash");
   end Test_Reader_Edges;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Caller.Create ("Version equals Cargo.toml", Test_Version'Access));
      Result.Add_Test (Caller.Create ("Error texts equal the Rust text", Test_Texts'Access));
      Result.Add_Test (Caller.Create ("Constants, Float and Long_Float", Test_Constants'Access));
      Result.Add_Test (Caller.Create ("Fixture row counts equal the Go reader", Test_Row_Counts'Access));
      Result.Add_Test (Caller.Create ("Fixture reader edges", Test_Reader_Edges'Access));
      return Result;
   end Suite;

   procedure Run is new AUnit.Run.Test_Runner (Suite);

   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Run (Reporter);
end Test_Main;
