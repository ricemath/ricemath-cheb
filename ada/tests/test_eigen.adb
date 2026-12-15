with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Ricemath_Cheb;         use Ricemath_Cheb;
with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Cheb.Eigen;

package body Test_Eigen is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;

   package Caller is new AUnit.Test_Caller (Fixture);

   type Fields is array (Positive range <>) of Unbounded_String;

   function Split (S : String; Sep : Character) return Fields;
   function Num (S : String) return Long_Float;
   procedure Check (Ok : Boolean; Text : String);
   function Rows (Path : String; Header : Boolean) return Fields;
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

   function Big return Long_Float
   is (Long_Float'Last);

   --  Python float text to Long_Float (Ada needs a dot before an exponent).
   function Num (S : String) return Long_Float is
      E : constant Natural := Ada.Strings.Fixed.Index (S, "e");
   begin
      if S = "nan" then
         return Long_Float'Invalid_Value;
      elsif S = "inf" then
         return Big * 2.0;
      elsif S = "-inf" then
         return -(Big * 2.0);
      elsif E > 0 and then Ada.Strings.Fixed.Index (S, ".") = 0 then
         return
           Long_Float'Value (S (S'First .. E - 1) & ".0" & S (E .. S'Last));
      end if;
      return Long_Float'Value (S);
   end Num;

   procedure Check (Ok : Boolean; Text : String) is
   begin
      AUnit.Assertions.Assert (Ok, Text);
   end Check;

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
         when Empty_Slice     => Names.To_String (E.Empty_Name),
         when others          => "");

   --  The data lines of a fixture file (no comments; Header skips the column line).
   function Rows (Path : String; Header : Boolean) return Fields is
      File   : Ada.Text_IO.File_Type;
      Result : Unbounded_String;
      Skip   : Boolean := Header;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               if Skip then
                  Skip := False;
               else
                  Append (Result, Line & ASCII.LF);
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return Split (Slice (Result, 1, Length (Result) - 1), ASCII.LF);
   end Rows;

   generic
      type Real is digits <>;
      Suffix : String;
   procedure Replay;

   procedure Replay is
      package K is new Ricemath_Cheb.Eigen (Real);
      use K;
      E : Error;
      function List (S : String) return Vector;
      procedure Match (Re, Im : Vector; F : Fields; Tag : String);
      procedure Fixtures;
      procedure Errors;
      procedure Boundaries;
      procedure Blocks;
      procedure Regressions;

      function List (S : String) return Vector is
         Parts : constant Fields := Split (S, ',');
         V     : Vector (0 .. Parts'Length - 1);
      begin
         for I in Parts'Range loop
            V (I - 1) := Real (Num (To_String (Parts (I))));
         end loop;
         return V;
      end List;

      --  Given an oracle spectrum, when matched to unused roots, then the complex
      --  distance is at most k * unit, as in the Rust replay for both types.
      procedure Match (Re, Im : Vector; F : Fields; Tag : String) is
         Ore                 : constant Fields :=
           Split (To_String (F (4)), ',');
         Oim                 : constant Fields :=
           Split (To_String (F (5)), ',');
         U                   : constant Fields :=
           Split (To_String (F (6)), ',');
         K                   : constant Long_Float := Num (To_String (F (7)));
         Used                : array (Re'Range) of Boolean :=
           [others => False];
         Best                : Natural;
         D, Distance, Dr, Di : Long_Float;
      begin
         for I in 1 .. Re'Last loop
            Check
              (Re (I) > Re (I - 1)
               or else (Re (I) = Re (I - 1) and then Im (I) >= Im (I - 1)),
               Tag & ": sorted");
         end loop;
         for I in Ore'Range loop
            Distance := Long_Float'Last;
            Best := 0;
            for J in Re'Range loop
               Dr := Long_Float (Re (J)) - Num (To_String (Ore (I)));
               Di := Long_Float (Im (J)) - Num (To_String (Oim (I)));
               D :=
                 Ada.Numerics.Long_Elementary_Functions.Sqrt
                   (Dr * Dr + Di * Di);
               if not Used (J) and then D < Distance then
                  Best := J;
                  Distance := D;
               end if;
            end loop;
            Used (Best) := True;
            Check
              (Distance <= K * Num (To_String (U (I))),
               Tag & ": root" & I'Image & " distance" & Distance'Image);
         end loop;
      end Match;

      procedure Fixtures is
         Count : Natural := 0;
      begin
         for Row of Rows ("tests/fixtures/eigen" & Suffix & ".tsv", True) loop
            declare
               F      : constant Fields := Split (To_String (Row), ASCII.HT);
               N      : constant Natural := Natural'Value (To_String (F (2)));
               H      : Vector := List (To_String (F (3)));
               Re, Im : Vector (0 .. N - 1) := [others => 7.0];
               Tag    : constant String :=
                 "eigen" & Suffix & " " & To_String (F (1));
            begin
               Hessenberg_Eigenvalues (H, Size_Type (N), Re, Im, E);
               Check (E.Kind = Ok, Tag & ": " & Display (E));
               Match (Re, Im, F, Tag);
               Count := Count + 1;
            end;
         end loop;
         Check (Count = 18, "eigen fixture count");
      end Fixtures;

      --  Given invalid inputs, when checked in Rust order, then the error kind,
      --  name and text agree, and no output is changed.
      procedure Errors is
         H      : Vector (0 .. 8) := [others => 1.0];
         Re, Im : Vector (0 .. 2) := [others => 7.0];
         function Huge return Real
         is (Real'Last);
         procedure Expect (N, Nh, Nr, Ni : Natural; Want : Error);
         procedure Expect (N, Nh, Nr, Ni : Natural; Want : Error) is
         begin
            Hessenberg_Eigenvalues
              (H (0 .. Nh - 1),
               Size_Type (N),
               Re (0 .. Nr - 1),
               Im (0 .. Ni - 1),
               E);
            Check
              (Kind_Name (E) = Kind_Name (Want)
               and then Label_Of (E) = Label_Of (Want)
               and then Display (E) = Display (Want),
               "error: " & Display (E));
            Check (Re = [7.0, 7.0, 7.0] and then Im = Re, "outputs changed");
         end Expect;
      begin
         Expect (0, 0, 0, 0, (Empty_Slice, Name ("h")));
         Expect (257, 0, 0, 0, (Too_Large, Name ("n"), 257, 256));
         Expect (2, 3, 1, 1, (Length_Mismatch, Name ("h"), 4, 3));
         Expect (2, 4, 1, 1, (Length_Mismatch, Name ("re"), 2, 1));
         Expect (2, 4, 2, 3, (Length_Mismatch, Name ("im"), 2, 3));
         Check (H = [H'Range => 1.0], "matrix changed on length error");
         for I in H'Range loop
            if I /= 6 then
               H (I) := Real'Invalid_Value;
               Expect
                 (3,
                  9,
                  3,
                  3,
                  (Invalid_Input, Name ("h"), Name ("must be finite")));
               Check (not H (I)'Valid, "nonfinite input changed");
               H (I) := 1.0;
            end if;
         end loop;
         for Sign in -1 .. 1 loop
            if Sign /= 0 then
               H (4) := Real (Sign) * Huge * 2.0;
               Expect
                 (3,
                  9,
                  3,
                  3,
                  (Invalid_Input, Name ("h"), Name ("must be finite")));
               Check (not H (4)'Valid, "infinite input changed");
            end if;
         end loop;
      end Errors;

      --  Given triangular matrices up to Max_Order and extreme powers of two,
      --  when solved, then diagonal roots are exact and ignored NaNs are cleared.
      procedure Boundaries is
         Sizes  : constant array (Positive range <>) of Positive :=
           [1, 2, 3, 256];
         Scales : constant Vector :=
           [0.0, 2.0**(-120), 1.0, 2.0**120, Real'Last, Real'Succ (0.0)];
      begin
         for N of Sizes loop
            for Scale of Scales loop
               declare
                  H  : Vector (7 .. 7 + N * N - 1) := [others => 0.0];
                  Re : Vector (3 .. N + 2) := [others => 7.0];
                  Im : Vector (5 .. N + 4) := [others => 7.0];
               begin
                  for I in 0 .. N - 1 loop
                     H (7 + I * N + I) := (Real (N - I) / Real (N)) * Scale;
                     for J in 0 .. I - 2 loop
                        H (7 + I * N + J) := Real'Invalid_Value;
                     end loop;
                  end loop;
                  Hessenberg_Eigenvalues (H, Size_Type (N), Re, Im, E);
                  Check (E.Kind = Ok, "boundary error: " & Display (E));
                  for I in 0 .. N - 1 loop
                     Check
                       (Re (3 + I) = (Real (I + 1) / Real (N)) * Scale
                        and then Im (5 + I) = 0.0,
                        "boundary root");
                     for J in 0 .. I - 2 loop
                        Check (H (7 + I * N + J) = 0.0, "ignored lower entry");
                     end loop;
                  end loop;
               end;
            end loop;
         end loop;
      end Boundaries;

      procedure Blocks is
         H      : Vector :=
           [0.0,
            -1.0,
            0.0,
            0.0,
            1.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            -1.0,
            0.0,
            0.0,
            1.0,
            0.0];
         Re, Im : Vector (0 .. 3) := [others => 7.0];
         Cycle  : Vector := [0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
         Chain  : Vector := [1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 1.0];
         Tiny64 : constant Long_Float := Num ("1e-100");
         Tiny   : constant Real :=
           (if Real'Digits > 6 then Real (Tiny64) else 2.0**(-100));
         Stuck  : Vector :=
           [1.0,
            0.0,
            0.0,
            0.0,
            0.0,
            Tiny,
            0.0,
            0.0,
            0.0,
            Tiny,
            Tiny,
            0.0,
            0.0,
            0.0,
            Tiny,
            Tiny];
      begin
         Hessenberg_Eigenvalues (H, 4, Re, Im, E);
         Check
           (E.Kind = Ok
            and then Re = [0.0, 0.0, 0.0, 0.0]
            and then Im = [-1.0, -1.0, 1.0, 1.0],
            "complex pairs");
         Hessenberg_Eigenvalues (Chain, 3, Re (0 .. 2), Im (0 .. 2), E);
         Check
           (E.Kind = Ok
            and then Re (0 .. 2) = [1.0, 1.0, 1.0]
            and then Im (0 .. 2) = [0.0, 0.0, 0.0],
            "Jordan chain");
         Hessenberg_Eigenvalues (Cycle, 3, Re (0 .. 2), Im (0 .. 2), E);
         Check
           (E.Kind = Ok
            and then abs (Re (0) + 0.5) < 64.0 * Real'Model_Epsilon
            and then abs (Re (2) - 1.0) < 64.0 * Real'Model_Epsilon,
            "exceptional shift");
         Check
           (abs (Im (0)
                 + Real (Ada.Numerics.Long_Elementary_Functions.Sqrt (3.0))
                   / 2.0)
            < 64.0 * Real'Model_Epsilon
            and then abs (Im (1)
                          - Real
                              (Ada.Numerics.Long_Elementary_Functions.Sqrt
                                 (3.0))
                            / 2.0)
                     < 64.0 * Real'Model_Epsilon
            and then Im (2) = 0.0,
            "cube roots imaginary parts");
         if Real'Digits > 6 then
            Hessenberg_Eigenvalues (Stuck, 4, Re, Im, E);
            Check
              (E.Kind = No_Convergence
               and then Display (E) = "no convergence: Francis QR",
               "QR iteration limit");
         end if;
      end Blocks;
      --  Given the Rust scaling, quadratic and split cases, when solved, then
      --  exact roots and cleared splits are retained for both float types.
      procedure Regressions is
         H      : Vector (0 .. 35) := [others => 0.0];
         Re, Im : Vector (0 .. 5) := [others => 7.0];
         Pair   : Vector := [1.0, 0.0, 0.0, 2.0**(-100)];
         Base   : constant Vector :=
           [0.0, 0.0, 6.0, 1.0, 0.0, -11.0, 0.0, 1.0, 6.0];
         Work   : Vector := Base;
         Br, Bi : Vector (0 .. 2) := [others => 0.0];
      begin
         for I in 0 .. 5 loop
            H (I * 7) := 1.0;
         end loop;
         H (6) := Real'Model_Epsilon;
         H (27) := Real'Model_Epsilon;
         H (29) := -1.0;
         H (34) := 1.0;
         Hessenberg_Eigenvalues (H, 6, Re, Im, E);
         Check
           (E.Kind = Ok and then H (6) = 0.0 and then H (27) = 0.0,
            "clear tiny splits");
         for Sign in 0 .. 1 loop
            Hessenberg_Eigenvalues (Pair, 2, Re (0 .. 1), Im (0 .. 1), E);
            Check
              (E.Kind = Ok
               and then (if Sign = 0
                         then Re (0 .. 1) = [2.0**(-100), 1.0]
                         else Re (0 .. 1) = [-1.0, -2.0**(-100)]),
               "stable quadratic roots");
            Pair := [-1.0, 0.0, 0.0, -2.0**(-100)];
         end loop;
         Hessenberg_Eigenvalues (Work, 3, Br, Bi, E);
         Check (E.Kind = Ok, "base companion");
         for Power in -3 .. 3 loop
            declare
               Scale : constant Real := 2.0**(Power * 30);
            begin
               Work := Base;
               for V of Work loop
                  V := V * Scale;
               end loop;
               Hessenberg_Eigenvalues (Work, 3, Re (0 .. 2), Im (0 .. 2), E);
               Check (E.Kind = Ok, "scaled companion");
               for I in 0 .. 2 loop
                  Check
                    (Re (I) = Br (I) * Scale and then Im (I) = Bi (I) * Scale,
                     "power of two preserves root bits");
               end loop;
            end;
         end loop;
      end Regressions;
   begin
      Fixtures;
      Errors;
      Boundaries;
      Blocks;
      Regressions;
   end Replay;

   procedure Replay_F64 is new Replay (Long_Float, "");
   procedure Replay_F32 is new Replay (Float, "_f32");
   procedure Test_F64 (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Replay_F64;
   end Test_F64;
   procedure Test_F32 (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Replay_F32;
   end Test_F32;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test
        (Caller.Create ("Eigen replay and boundaries, f64", Test_F64'Access));
      Result.Add_Test
        (Caller.Create ("Eigen replay and boundaries, f32", Test_F32'Access));
      return Result;
   end Suite;
end Test_Eigen;
