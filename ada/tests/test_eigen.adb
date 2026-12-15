with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Ricemath_Cheb;         use Ricemath_Cheb;
with Ricemath_Cheb.Eigen;

package body Test_Eigen is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   package Caller is new AUnit.Test_Caller (Fixture);
   type Fields is array (Positive range <>) of Unbounded_String;
   function Split (S : String; Sep : Character) return Fields;
   function Num (S : String) return Long_Float;
   procedure Check (Ok : Boolean; Text : String);
   function Rows (Path, Header : String) return Fields;
   procedure Test_F64 (T : in out Fixture);
   procedure Test_F32 (T : in out Fixture);
   --  Splits S at every Sep.
   function Split (S : String; Sep : Character) return Fields is
      Result : Fields (1 .. 1 + Ada.Strings.Fixed.Count (S, "" & Sep));
      First  : Positive := S'First;
      Index  : Positive := 1;
   begin
      for I in S'Range loop
         if S (I) = Sep then
            Result (Index) := To_Unbounded_String (S (First .. I - 1));
            Index := Index + 1;
            First := I + 1;
         end if;
      end loop;
      Result (Index) := To_Unbounded_String (S (First .. S'Last));
      return Result;
   end Split;
   --  Python float text to Long_Float (Ada needs a dot before an exponent).
   function Num (S : String) return Long_Float is
      E : constant Natural := Ada.Strings.Fixed.Index (S, "e");
   begin
      if E > 0 and then Ada.Strings.Fixed.Index (S, ".") = 0 then
         return
           Long_Float'Value (S (S'First .. E - 1) & ".0" & S (E .. S'Last));
      end if;
      return Long_Float'Value (S);
   end Num;
   procedure Check (Ok : Boolean; Text : String) is
   begin
      AUnit.Assertions.Assert (Ok, Text);
   end Check;
   --  The Rust variant name of the error kind, then the input name.
   function Kind_Name (E : Error) return String
   is (case E.Kind is
         when Ok              => "Ok",
         when Invalid_Input   => "InvalidInput",
         when Too_Large       => "TooLarge",
         when Length_Mismatch => "LengthMismatch",
         when Slice_Too_Short => "SliceTooShort",
         when Empty_Slice     => "EmptySlice",
         when No_Convergence  => "NoConvergence");
   function Label_Of (E : Error) return String
   is (case E.Kind is
         when Invalid_Input   => Names.To_String (E.Input_Name),
         when Too_Large       => Names.To_String (E.Large_Name),
         when Length_Mismatch => Names.To_String (E.Mismatch_Name),
         when Slice_Too_Short => Names.To_String (E.Short_Name),
         when Empty_Slice     => Names.To_String (E.Empty_Name),
         when others          => "");
   --  The data lines of a fixture file (no comments, no header row).
   function Rows (Path, Header : String) return Fields is
      File   : Ada.Text_IO.File_Type;
      Result : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0
              and then Line (Line'First) /= '#'
              and then (Header = ""
                        or else Ada.Strings.Fixed.Index (Line, Header) /= 1)
            then
               Append (Result, Line & ASCII.LF);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return Split (Slice (Result, 1, Length (Result) - 1), ASCII.LF);
   end Rows;
   generic
      type Real is digits <>;
      Label, Suffix : String;
   package Cases is
      procedure Run;
   end Cases;
   package body Cases is
      package A is new Ricemath_Cheb.Eigen (Real);
      package Fn is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);
      use A;
      procedure Replay_Rows;
      procedure Errors;
      procedure Boundaries;
      procedure Chains;
      procedure Small_Roots;
      function List (S : String) return Vector;
      function List (S : String) return Vector is
         Parts : constant Fields := Split (S, ',');
         V     : Vector (0 .. Parts'Length - 1);
      begin
         for I in Parts'Range loop
            V (I - 1) := Real (Num (To_String (Parts (I))));
         end loop;
         return V;
      end List;
      --  Given all fixture rows, when solved, then match unused oracle values.
      procedure Replay_Rows is
         Count : Natural := 0;
      begin
         for Row of Rows ("tests/fixtures/eigen" & Suffix & ".tsv", "matrix")
         loop
            declare
               F                 : constant Fields :=
                 Split (To_String (Row), ASCII.HT);
               N                 : constant Positive :=
                 Positive'Value (To_String (F (2)));
               H                 : Vector := List (To_String (F (3)));
               R, Im             : Vector (0 .. N - 1) := [others => 0.0];
               Used              : array (R'Range) of Boolean :=
                 [others => False];
               Refs              : constant Fields :=
                 Split (To_String (F (4)), ',');
               Ims               : constant Fields :=
                 Split (To_String (F (5)), ',');
               Units             : constant Fields :=
                 Split (To_String (F (6)), ',');
               K                 : constant Long_Float :=
                 Num (To_String (F (7)));
               Tag               : constant String :=
                 Label & " " & To_String (F (1));
               E                 : Error;
               Best              : Natural;
               Distance, D, X, Y : Long_Float;
            begin
               Hessenberg_Eigenvalues (H, Size_Type (N), R, Im, E);
               Check (E.Kind = Ok, Tag & ": " & Display (E));
               for I in 1 .. N - 1 loop
                  Check
                    (R (I) > R (I - 1)
                     or else (R (I) = R (I - 1) and then Im (I) >= Im (I - 1)),
                     Tag & ": sorted");
               end loop;
               for I in Refs'Range loop
                  Best := 0;
                  Distance := Long_Float'Last;
                  for J in R'Range loop
                     X := Long_Float (R (J)) - Num (To_String (Refs (I)));
                     Y := Long_Float (Im (J)) - Num (To_String (Ims (I)));
                     D := Fn.Sqrt (X * X + Y * Y);
                     if not Used (J) and then D < Distance then
                        Best := J;
                        Distance := D;
                     end if;
                  end loop;
                  Used (Best) := True;
                  Check
                    (Distance <= K * Num (To_String (Units (I))),
                     Tag & ": bound");
               end loop;
               Count := Count + 1;
            end;
         end loop;
         Check (Count = 18, Label & ": all eigen rows");
      end Replay_Rows;
      --  Given invalid inputs, when checked, then return the first error without writes.
      procedure Errors is
         H     : Vector (5 .. 8) := [others => 1.0];
         R, Im : Vector (7 .. 8) := [others => 7.0];
         E     : Error;
         function Huge return Real
         is (Real'Last);
         procedure Expect (Kind, Input : String);
         procedure Expect (Kind, Input : String) is
         begin
            Check
              (Kind_Name (E) = Kind and then Label_Of (E) = Input,
               Label & ": error " & Display (E));
            Check (R = [7.0, 7.0] and then Im = R, "outputs preserved");
         end Expect;
      begin
         Hessenberg_Eigenvalues (H, 0, R, Im, E);
         Expect ("EmptySlice", "h");
         Hessenberg_Eigenvalues (H, 257, R, Im, E);
         Expect ("TooLarge", "n");
         Check
           (E.Large_Value = 257 and then E.Large_Max = 256,
            "order error detail");
         Hessenberg_Eigenvalues (H (5 .. 7), 2, R, Im, E);
         Expect ("LengthMismatch", "h");
         Check (E.Expected = 4 and then E.Found = 3, "h length detail");
         Hessenberg_Eigenvalues (H, 2, R (7 .. 7), Im, E);
         Expect ("LengthMismatch", "re");
         Hessenberg_Eigenvalues (H, 2, R, Im (7 .. 7), E);
         Expect ("LengthMismatch", "im");
         Check (H = [1.0, 1.0, 1.0, 1.0], "matrix preserved");
         for I in H'Range loop
            H (I) := Real'Invalid_Value;
            Hessenberg_Eigenvalues (H, 2, R, Im, E);
            Expect ("InvalidInput", "h");
            Check
              (Display (E) = "invalid input h: must be finite",
               "finite reason");
            H (I) := 1.0;
         end loop;
         for Sign of Vector'[-1.0, 1.0] loop
            H (5) := Sign * (Huge * 2.0);
            Hessenberg_Eigenvalues (H, 2, R, Im, E);
            Expect ("InvalidInput", "h");
         end loop;
      end Errors;
      --  Given triangular matrices, when solved, then clear ignored entries and sort.
      procedure Boundaries is
         type Orders is array (Positive range <>) of Positive;
         Ns     : constant Orders := [1, 2, 3, 256];
         Scales : constant Vector := [0.0, 2.0**(-120), 1.0, 2.0**120];
         E      : Error;
      begin
         for N of Ns loop
            for Scale of Scales loop
               declare
                  H     : Vector (3 .. N * N + 2) := [others => 0.0];
                  R, Im : Vector (5 .. N + 4) := [others => 7.0];
               begin
                  for I in 0 .. N - 1 loop
                     H (3 + I * N + I) := Real (N - I) / Real (N) * Scale;
                     for J in 0 .. I - 2 loop
                        H (3 + I * N + J) := Real'Invalid_Value;
                     end loop;
                  end loop;
                  Hessenberg_Eigenvalues (H, Size_Type (N), R, Im, E);
                  Check (E.Kind = Ok, "triangular: " & Display (E));
                  for I in 0 .. N - 1 loop
                     Check
                       (R (5 + I) = Real (I + 1) / Real (N) * Scale
                        and then Im (5 + I) = 0.0,
                        "scaled diagonal");
                     for J in 0 .. I - 2 loop
                        Check (H (3 + I * N + J) = 0.0, "cleared lower band");
                     end loop;
                  end loop;
               end;
            end loop;
         end loop;
      end Boundaries;
      --  Given Jordan chains and a complex pair, when solved, then retain multiplicity.
      procedure Chains is
         H       : Vector := [1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 1.0];
         R, Im   : Vector (0 .. 2) := [others => 7.0];
         Split_H : Vector :=
           [17.0,
            2.0,
            3.0,
            4.0,
            0.0,
            1.0,
            0.0,
            0.0,
            0.0,
            1.0,
            1.0,
            0.0,
            0.0,
            0.0,
            1.0,
            1.0];
         R4, I4  : Vector (0 .. 3) := [others => 0.0];
         Pair    : Vector := [0.0, -1.0, 1.0, 0.0];
         R2, I2  : Vector (0 .. 1) := [others => 0.0];
         E       : Error;
      begin
         Hessenberg_Eigenvalues (H, 3, R, Im, E);
         Check
           (E.Kind = Ok
            and then R = [1.0, 1.0, 1.0]
            and then Im = [0.0, 0.0, 0.0],
            "Jordan roots");
         Check
           (H = [1.0, -1.0, 0.0, 0.0, 1.0, -1.0, 0.0, 0.0, 1.0],
            "Jordan step");
         Hessenberg_Eigenvalues (Split_H, 4, R4, I4, E);
         Check
           (E.Kind = Ok and then R4 = [1.0, 1.0, 1.0, 17.0], "split Jordan");
         Hessenberg_Eigenvalues (Pair, 2, R2, I2, E);
         Check
           (E.Kind = Ok and then R2 = [0.0, 0.0] and then I2 = [-1.0, 1.0],
            "complex pair sort");
      end Chains;
      --  Given roots with different scales, when solved, then keep the small root.
      procedure Small_Roots is
         Tiny  : constant Real := 2.0**(-100);
         H     : Vector := [1.0, 0.0, 1.0, Tiny];
         R, Im : Vector (0 .. 1) := [others => 0.0];
         E     : Error;
      begin
         --  A coupled two by two block prevents scalar deflation.
         Hessenberg_Eigenvalues (H, 2, R, Im, E);
         Check (E.Kind = Ok and then R = [Tiny, 1.0], "stable small root");
         H := [-1.0, 0.0, 1.0, -Tiny];
         Hessenberg_Eigenvalues (H, 2, R, Im, E);
         Check
           (E.Kind = Ok and then R = [-1.0, -Tiny], "stable negative roots");
         for V of
           Vector'
             [0.0,
              0.25,
              0.5,
              1.0,
              2.0,
              8.0,
              Real'Model_Small,
              Real'Succ (0.0),
              Real'Last]
         loop
            declare
               Scalar         : Vector := [V];
               Out_Re, Out_Im : Vector (0 .. 0) := [others => 7.0];
            begin
               Hessenberg_Eigenvalues (Scalar, 1, Out_Re, Out_Im, E);
               Check
                 (E.Kind = Ok
                  and then Out_Re (0) = V
                  and then Out_Im (0) = 0.0,
                  "scalar scale extremes");
            end;
         end loop;
      end Small_Roots;
      procedure Run is
      begin
         Replay_Rows;
         Errors;
         Boundaries;
         Chains;
         Small_Roots;
      end Run;
   end Cases;
   package Replay_F64 is new Cases (Long_Float, "f64", "");
   package Replay_F32 is new Cases (Float, "f32", "_f32");
   procedure Test_F64 (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Replay_F64.Run;
   end Test_F64;
   procedure Test_F32 (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Replay_F32.Run;
   end Test_F32;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Caller.Create ("Eigen replay, f64", Test_F64'Access));
      Result.Add_Test (Caller.Create ("Eigen replay, f32", Test_F32'Access));
      return Result;
   end Suite;
end Test_Eigen;
