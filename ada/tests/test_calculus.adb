with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Ricemath_Cheb;         use Ricemath_Cheb;
with Ricemath_Cheb.Calculus;

package body Test_Calculus is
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
      Label : String;
      Suffix : String;
      Eps : Long_Float;
   procedure Replay;

   procedure Replay is
      package K is new Ricemath_Cheb.Calculus (Real);
      use K;
      package Cl renames K.C;
      use type Cl.Vector;

      function List (S : String) return Vector;
      procedure Close
        (At_Row : String; Y : Vector; O : String; Bound : Long_Float);
      procedure Expect (E : Error; Kind, Name, At_Row : String);
      procedure Replay_Calculus;
      procedure Replay_Eval;
      procedure Replay_Calculus2;
      procedure Replay_Weights;
      procedure Edge_Cases;

      function List (S : String) return Vector is
         Parts  : constant Fields := Split (S, ',');
         Result : Vector (0 .. Parts'Length - 1);
      begin
         if S = "" then
            return [];
         end if;
         for I in Parts'Range loop
            Result (I - 1) := Real (Num (To_String (Parts (I))));
         end loop;
         return Result;
      end List;

      --  |y - o| <= bound for each entry, in Long_Float.
      procedure Close
        (At_Row : String; Y : Vector; O : String; Bound : Long_Float)
      is
         Want : constant Fields := Split (O, ',');
      begin
         Check (Y'Length = Want'Length, At_Row & ": length");
         for I in Y'Range loop
            Check
              (abs (Long_Float (Y (I)) - Num (To_String (Want (I + 1))))
               <= Bound,
               At_Row & ": value" & I'Image);
         end loop;
      end Close;

      procedure Expect (E : Error; Kind, Name, At_Row : String) is
      begin
         Check
           (Kind_Name (E) = Kind and then Label_Of (E) = Name,
            At_Row & ": got " & Kind_Name (E) & " " & Label_Of (E));
      end Expect;

      One   : constant Vector := [1.0];
      Empty : constant Vector (1 .. 0) := [];
      Large : constant Vector (0 .. Natural (Max_Len)) := [others => 0.0];
      E     : Error;

      --  Given the rows of calculus.tsv, when replayed, then every value is within k * unit.
      procedure Replay_Calculus is
         Count : Natural := 0;
      begin
         for Row of Rows ("tests/fixtures/calculus" & Suffix & ".tsv", True)
         loop
            declare
               F     : constant Fields := Split (To_String (Row), ASCII.HT);
               Op    : constant String := To_String (F (1));
               Lo    : constant Real := Real (Num (To_String (F (3))));
               Hi    : constant Real := Real (Num (To_String (F (4))));
               C     : constant Vector := List (To_String (F (5)));
               Bound : constant Long_Float :=
                 Num (To_String (F (7))) * Num (To_String (F (8)));
               Tag   : constant String :=
                 Label & " " & Op & " " & To_String (F (2));
               Y     :
                 Vector (0 .. C'Length - (if Op = "integral" then 0 else 1)) :=
                   [others => 0.0];
               V     : Real := 0.0;
            begin
               if Op = "derivative" then
                  Derivative (Lo, Hi, C, Y, E);
               elsif Op = "integral" then
                  Integral (Lo, Hi, C, Y, E);
               else
                  Definite_Integral (Lo, Hi, C, V, E);
               end if;
               Check (E.Kind = Ok, Tag & ": error " & Kind_Name (E));
               Close
                 (Tag,
                  (if Op = "definite_integral" then [V] else Y),
                  To_String (F (6)),
                  Bound);
               Count := Count + 1;
            end;
         end loop;
         Check (Count = 108, Label & ": calculus rows" & Count'Image);
      end Replay_Calculus;

      --  Given the rows of eval.tsv, when replayed, then each value is within k eps (csum + dterm).
      procedure Replay_Eval is
         Count : Natural := 0;
         Unit  : Natural := 0;
      begin
         for Row of Rows ("tests/fixtures/eval" & Suffix & ".tsv", True) loop
            declare
               F     : constant Fields := Split (To_String (Row), ASCII.HT);
               Lo    : constant Real := Real (Num (To_String (F (2))));
               Hi    : constant Real := Real (Num (To_String (F (3))));
               T     : constant Real := Real (Num (To_String (F (4))));
               C     : constant Vector := List (To_String (F (5)));
               Bound : constant Long_Float :=
                 Num (To_String (F (10)))
                 * Eps
                 * (Num (To_String (F (8))) + Num (To_String (F (9))));
               Tag   : constant String := Label & " eval " & To_String (F (1));
               Y     : Real := 0.0;
            begin
               Cl.Eval_Series_On (Lo, Hi, C, T, Y, E);
               Check (E.Kind = Ok, Tag & ": error " & Kind_Name (E));
               Close (Tag, [Y], To_String (F (6)), Bound);
               if Lo = -1.0 and then Hi = 1.0 then
                  Y := 0.0;
                  Cl.Eval_Series (C, T, Y, E);
                  Check (E.Kind = Ok, Tag & ": unit error");
                  Close (Tag & " unit", [Y], To_String (F (6)), Bound);
                  Unit := Unit + 1;
               end if;
               Count := Count + 1;
            end;
         end loop;
         Check (Count = 728 and then Unit = 182, Label & ": eval rows");
      end Replay_Eval;

      --  Given the rows of calculus2.tsv, when replayed, then values are within unit * k
      --  and error rows give the error kind and input name.
      procedure Replay_Calculus2 is
         Count : Natural := 0;
      begin
         for Row of Rows ("tests/data/calculus2" & Suffix & ".tsv", False) loop
            declare
               F     : constant Fields := Split (To_String (Row), ASCII.HT);
               Op    : constant String := To_String (F (1));
               Lo    : constant Real := Real (Num (To_String (F (2))));
               Hi    : constant Real := Real (Num (To_String (F (3))));
               C     : constant Vector := List (To_String (F (4)));
               U     : constant Real := Real (Num (To_String (F (5))));
               V     : constant Real := Real (Num (To_String (F (6))));
               M     : constant Size_Type :=
                 Size_Type'Value (To_String (F (7)));
               Want  : constant String := To_String (F (8));
               Tag   : constant String := Label & " " & Op & " " & Want;
               Y     : Vector (0 .. C'Length - 1) := [others => 1.0];
               S     : Real := 1.0;
               Colon : constant Natural := Ada.Strings.Fixed.Index (Want, ":");
            begin
               if Op = "derivative_at" then
                  Derivative_At (Lo, Hi, C, U, S, E);
               elsif Op = "derivative_n" then
                  Derivative_N (Lo, Hi, C, M, Y, E);
               else
                  Integral_Between (Lo, Hi, C, U, V, S, E);
               end if;
               if Colon > 0 then
                  Expect
                    (E,
                     Want (Want'First .. Colon - 1),
                     Want (Colon + 1 .. Want'Last),
                     Tag);
                  Check (S = 1.0, Tag & ": changed");
               else
                  Check (E.Kind = Ok, Tag & ": error " & Kind_Name (E));
                  Close
                    (Tag,
                     (if Op = "derivative_n" then Y else [S]),
                     Want,
                     Num (To_String (F (10))) * Num (To_String (F (11))));
                  Count := Count + 1;
               end if;
            end;
         end loop;
         Check (Count = 21, Label & ": calculus2 rows" & Count'Image);
      end Replay_Calculus2;

      --  Given the rows of quad_weights.tsv, when replayed, then both rules match the
      --  oracle within k eps and the weights sum to 2.
      procedure Replay_Weights is
         Count : Natural := 0;
      begin
         for Row of Rows ("tests/data/quad_weights" & Suffix & ".tsv", False)
         loop
            declare
               F     : constant Fields := Split (To_String (Row), ASCII.HT);
               N     : constant Natural := Natural'Value (To_String (F (2)));
               Bound : constant Long_Float :=
                 Num (To_String (F (7))) * Num (To_String (F (8)));
               Tag   : constant String := Label & " weights" & N'Image;
               Cc    : Vector (0 .. N - 1) := [others => 1.0];
               Fj    : Vector (0 .. N - 1) := [others => 1.0];
               Sum   : Real := 0.0;
            begin
               Clenshaw_Curtis_Weights (Cc, E);
               if N = 0 then
                  Expect (E, "EmptySlice", "out", Tag);
               elsif N > Natural (Max_Len) then
                  Expect (E, "TooLarge", "out", Tag);
               else
                  Check (E.Kind = Ok, Tag);
                  Fejer_Weights (Fj, E);
                  Check (E.Kind = Ok, Tag);
                  Close (Tag & " cc", Cc, To_String (F (3)), Bound);
                  Close (Tag & " fejer", Fj, To_String (F (5)), Bound);
                  for W of Cc loop
                     Sum := Sum + W;
                  end loop;
                  Check
                    (abs (Long_Float (Sum) - 2.0)
                     <= 16.0 * Eps * Long_Float (N),
                     Tag & ": mass");
               end if;
               Count := Count + 1;
            end;
         end loop;
         Check (Count = 37, Label & ": weight rows" & Count'Image);
      end Replay_Weights;

      --  Ports of the error cases of src/clenshaw.rs and tests/calculus2.rs.
      procedure Edge_Cases is
         Y    : Real := 7.0;
         Out1 : Vector (0 .. 0) := [1.0];
         Out0 : Vector (1 .. 0) := [];
      begin
         Cl.Eval_Series ([2.5], 0.3, Y, E);
         Check (E.Kind = Ok and then Y = 2.5, "single coefficient");
         Cl.Eval_Series ([0.0, 0.0, 0.0, 1.0], -1.0, Y, E);
         Check (E.Kind = Ok and then Y = -1.0, "T_3 (-1)");
         Cl.Eval_Series ([1.0, 2.0, 3.0], 0.5, Y, E);
         Check (E.Kind = Ok and then Y = 0.5, "doc example");
         Cl.Eval_Series (Empty, 0.0, Y, E);
         Expect (E, "EmptySlice", "coeffs", "empty");
         Cl.Eval_Series ([1.0, Real'Invalid_Value], 0.0, Y, E);
         Expect (E, "InvalidInput", "coeffs", "NaN coeffs");
         Cl.Eval_Series (One, Real'Invalid_Value, Y, E);
         Expect (E, "InvalidInput", "x", "NaN x");
         Cl.Eval_Series_On (-3.0, -2.5, One, Real'Invalid_Value, Y, E);
         Expect (E, "InvalidInput", "t", "NaN t");
         Cl.Eval_Series_On (0.0, 4.0, [0.0, 1.0], 3.0, Y, E);
         Check (E.Kind = Ok and then Y = 0.5, "T_1 on [0, 4]");
         Cl.Eval_Series (Large, 0.0, Y, E);
         Expect (E, "TooLarge", "coeffs", "large");
         Check (Y = 0.5, "value unchanged on error");
         Derivative_N (-1.0, 1.0, Large, Size_Type'Last, Out1, E);
         Expect (E, "TooLarge", "coeffs", "derivative_n large");
         Derivative_N (-1.0, 1.0, [1.0, 1.0], 0, Out1, E);
         Expect (E, "LengthMismatch", "out", "derivative_n out");
         Check (Out1 = [1.0], "out unchanged");
         Clenshaw_Curtis_Weights (Out0, E);
         Expect (E, "EmptySlice", "out", "weights empty");
         Derivative (-1.0, 1.0, [1.0], Out1, E);
         Check (E.Kind = Ok and then Out1 = [0.0], "derivative of a constant");
         Integral_Between (-1.0, 1.0, [1.0], -1.0, 1.0, Y, E);
         Check (E.Kind = Ok and then Y = 2.0, "integral of 1 on [-1, 1]");
      end Edge_Cases;
   begin
      Replay_Calculus;
      Replay_Eval;
      Replay_Calculus2;
      Replay_Weights;
      Edge_Cases;
   end Replay;

   procedure Replay_F64 is new Replay (Long_Float, "f64", "", 2.0**(-52));
   procedure Replay_F32 is new Replay (Float, "f32", "_f32", 2.0**(-23));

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
        (Caller.Create ("Calculus replay, f64", Test_F64'Access));
      Result.Add_Test
        (Caller.Create ("Calculus replay, f32", Test_F32'Access));
      return Result;
   end Suite;
end Test_Calculus;
