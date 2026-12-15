with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Ricemath_Cheb; use Ricemath_Cheb;
with Ricemath_Cheb.Algebra;

package body Test_Algebra is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;

   package Caller is new AUnit.Test_Caller (Fixture);

   type Fields is array (Positive range <>) of Unbounded_String;

   --  Splits S at every Sep.
   function Split (S : String; Sep : Character) return Fields is
      Count : constant Positive := 1 + Ada.Strings.Fixed.Count (S, "" & Sep);
      Result : Fields (1 .. Count);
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
         return Long_Float'Value (S (S'First .. E - 1) & ".0" & S (E .. S'Last));
      end if;
      return Long_Float'Value (S);
   end Num;

   procedure Check (Ok : Boolean; Text : String) is
   begin
      AUnit.Assertions.Assert (Ok, Text);
   end Check;

   --  The Rust variant name of the error kind.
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
         when Ok              => "",
         when Invalid_Input   => Names.To_String (E.Input_Name),
         when Too_Large       => Names.To_String (E.Large_Name),
         when Length_Mismatch => Names.To_String (E.Mismatch_Name),
         when Slice_Too_Short => Names.To_String (E.Short_Name),
         when Empty_Slice     => Names.To_String (E.Empty_Name),
         when No_Convergence  => "");

   --  Reads the data lines of a fixture file (no comments, no header row).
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
              and then (Header = "" or else Line (Line'First .. Line'First + Header'Length - 1) /= Header)
            then
               Append (Result, Line & ASCII.LF);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return Split (To_String (Result) (1 .. Length (Result) - 1), ASCII.LF);
   end Rows;

   generic
      type Real is digits <>;
      Label : String;
      Suffix : String;
   package Tests is
      procedure Replay_Algebra;
      procedure Product_Of_Values;
      procedure Replay_Monomial;
   end Tests;

   package body Tests is
      package A is new Ricemath_Cheb.Algebra (Real);
      use A;

      function List (S : String) return Vector is
         Parts  : constant Fields := Split (S, ',');
         Result : Vector (0 .. Parts'Length - 1);
      begin
         for I in Parts'Range loop
            Result (I - 1) := Real (Num (To_String (Parts (I))));
         end loop;
         return Result;
      end List;

      --  |y - o| <= k * unit for each entry, in Long_Float.
      procedure Close (At_Row : String; Y : Vector; O, Unit : String; K : Long_Float) is
         Want : constant Fields := Split (O, ',');
         Units : constant Fields := Split (Unit, ',');
      begin
         Check (Y'Length = Want'Length, At_Row & ": length");
         for I in Y'Range loop
            declare
               U : constant Long_Float :=
                 Num (To_String (Units (if Units'Length = 1 then 1 else I + 1)));
               W : constant Long_Float := Num (To_String (Want (I + 1)));
            begin
               Check (abs (Long_Float (Y (I)) - W) <= K * U, At_Row & ": value" & I'Image);
            end;
         end loop;
      end Close;

      procedure Expect (E : Error; Kind, Name : String; At_Row : String) is
      begin
         Check (Kind_Name (E) = Kind and then Label_Of (E) = Name,
                At_Row & ": got " & Kind_Name (E) & " " & Label_Of (E));
      end Expect;

      procedure Replay_Algebra is
         Table : constant Fields :=
           Rows ("tests/fixtures/algebra" & Suffix & ".tsv", "op" & ASCII.HT);
         Adds  : Natural := 0;
         Muls  : Natural := 0;
         E     : Error;
         One   : constant Vector := [1.0];
         NaN   : constant Vector := [Real'Invalid_Value];
      begin
         for Row of Table loop
            declare
               F   : constant Fields := Split (To_String (Row), ASCII.HT);
               Av  : constant Vector := List (To_String (F (3)));
               Bv  : constant Vector := List (To_String (F (4)));
               Y   : Vector (0 .. Natural'Value (To_String (F (5))) - 1) := [others => 0.0];
               Tag : constant String := Label & " " & To_String (F (1)) & " " & To_String (F (2));
            begin
               if To_String (F (1)) = "add" then
                  Series_Add (Av, Bv, Y, E);
                  Adds := Adds + 1;
               else
                  Series_Multiply (Av, Bv, Y, E);
                  Muls := Muls + 1;
               end if;
               Check (E.Kind = Ok, Tag & ": error " & Kind_Name (E));
               Close (Tag, Y, To_String (F (6)), To_String (F (7)), Num (To_String (F (8))));
            end;
         end loop;
         Check (Adds = 6 and then Muls = 22, Label & ": row counts");
         declare
            Empty : constant Vector (1 .. 0) := [];
            Z     : Vector (0 .. 0) := [0.0];
            Z2    : Vector (0 .. 1) := [0.0, 0.0];
         begin
            Series_Add (Empty, One, Z, E);
            Expect (E, "EmptySlice", "a", "add empty a");
            Series_Add (One, Empty, Z, E);
            Expect (E, "EmptySlice", "b", "add empty b");
            Series_Multiply (Empty, One, Z, E);
            Expect (E, "EmptySlice", "a", "multiply empty a");
            Series_Multiply (One, Empty, Z, E);
            Expect (E, "EmptySlice", "b", "multiply empty b");
            Series_Add (NaN, One, Z, E);
            Expect (E, "InvalidInput", "a", "add NaN a");
            Series_Multiply (One, [1.0, Real'Invalid_Value], Z2, E);
            Expect (E, "InvalidInput", "b", "multiply NaN b");
            Series_Add ([1.0, 1.0], One, Z, E);
            Expect (E, "LengthMismatch", "out", "add out length");
            Check (Z (0) = 0.0, "add: out unchanged on error");
            Series_Multiply (One, One, Z2 (1 .. 0), E);
            Expect (E, "EmptySlice", "out", "multiply empty out");
            declare
               Large : Vector (0 .. Natural (Max_Len)) := [others => 0.0];
            begin
               Series_Multiply (One, One, Large, E);
               Expect (E, "TooLarge", "out", "multiply large out");
            end;
         end;
      end Replay_Algebra;

      --  Port of product_matches_the_product_of_the_values: the product of two series,
      --  evaluated at points, equals the product of the evaluations (route P).
      procedure Product_Of_Values is
         Av : constant Vector := [1.0, 0.5, -0.25];
         Bv : constant Vector := [0.0, 2.0, 0.0, 1.0];
         P  : Vector (0 .. 5) := [others => 0.0];
         E  : Error;

         function Eval (C : Vector; X : Long_Float) return Long_Float is
            T0 : Long_Float := 1.0;
            T1 : Long_Float := X;
            S  : Long_Float := Long_Float (C (C'First));
         begin
            for K in 1 .. C'Length - 1 loop
               S := S + Long_Float (C (C'First + K)) * T1;
               declare
                  T2 : constant Long_Float := 2.0 * X * T1 - T0;
               begin
                  T0 := T1;
                  T1 := T2;
               end;
            end loop;
            return S;
         end Eval;
      begin
         Series_Multiply (Av, Bv, P, E);
         Check (E.Kind = Ok, "product: error");
         for K in 0 .. 20 loop
            declare
               X : constant Long_Float := -1.0 + 2.0 * Long_Float (K) / 20.0;
               Tol : constant Long_Float := 64.0 * Long_Float (Real'Epsilon);
            begin
               Check (abs (Eval (P, X) - Eval (Av, X) * Eval (Bv, X)) <= Tol,
                      Label & ": product at" & K'Image);
            end;
         end loop;
      end Product_Of_Values;

      --  Replay of tests/data/monomial*.tsv, with the checks of tests/monomial.rs.
      procedure Replay_Monomial is
         Table : constant Fields := Rows ("tests/data/monomial" & Suffix & ".tsv", "");
         Count : Natural := 0;
         E     : Error;
      begin
         for Row of Table loop
            declare
               F  : constant Fields := Split (To_String (Row), ASCII.HT);
               Op : constant String := To_String (F (1));
               Tag : constant String := Label & " " & Op;
            begin
               if To_String (F (2)) = "error" then
                  declare
                     Bad : constant Vector :=
                       (if To_String (F (3)) = "empty" then Vector'(1 .. 0 => 0.0)
                        else [Real'Invalid_Value]);
                     Y   : Vector (0 .. 1) := [others => 1.0];
                     W   : Vector (0 .. 1) := [others => 1.0];
                  begin
                     if Op = "series_multiply_x" then
                        Series_Multiply_X (Bad, Y, E);
                     elsif Op = "series_from_monomial" then
                        Series_From_Monomial (Bad, Y, E);
                     else
                        Series_To_Monomial (Bad, Y, W, E);
                     end if;
                     Expect (E, To_String (F (4)), To_String (F (5)), Tag);
                     Check (Y = [1.0, 1.0] and then W = [1.0, 1.0], Tag & ": changed");
                  end;
               else
                  declare
                     Av : constant Vector := List (To_String (F (2)));
                     Want : constant Fields := Split (To_String (F (3)), ',');
                     Y  : Vector (0 .. Want'Length - 1) := [others => 0.0];
                     W  : Vector (0 .. 2 * Av'Length) := [others => 1.0];
                  begin
                     if Op = "series_multiply_x" then
                        Series_Multiply_X (Av, Y, E);
                     elsif Op = "series_from_monomial" then
                        Series_From_Monomial (Av, Y, E);
                     else
                        Series_To_Monomial (Av, Y, W, E);
                        Check (W (W'Last) = 1.0, Tag & ": extra work changed");
                     end if;
                     Check (E.Kind = Ok, Tag & ": error " & Kind_Name (E));
                     Close (Tag, Y, To_String (F (3)), To_String (F (4)),
                            Num (To_String (F (5))));
                     Count := Count + 1;
                  end;
               end if;
            end;
         end loop;
         Check (Count = 27, Label & ": monomial rows" & Count'Image);
      end Replay_Monomial;
   end Tests;

   --  Edge cases of tests/monomial.rs: too large, wrong length, short work.
   procedure Edge_Cases is
      package Ta is new Ricemath_Cheb.Algebra (Long_Float);
      use Ta;
      E     : Error;
      Out3  : Vector (0 .. 2) := [others => 7.0];
      Wk    : Vector (0 .. 0) := [8.0];
      Large : constant Vector (0 .. Natural (Max_Len)) := [others => 0.0];
   begin
      Series_Multiply_X (Large, Out3, E);
      Check (E.Kind = Too_Large, "multiply_x too large");
      Series_From_Monomial ([1.0], Out3, E);
      Check (E.Kind = Length_Mismatch and then Out3 = [7.0, 7.0, 7.0], "from_monomial length");
      Series_To_Monomial ([1.0], Out3 (0 .. 0), Wk, E);
      Check (E.Kind = Slice_Too_Short and then Wk = [8.0], "work too short");
      declare
         C : Vector (0 .. 20) := [others => 0.0];
         X : Vector (0 .. 21) := [others => 0.0];
         P : Vector (0 .. 21) := [others => 0.0];
      begin
         C (20) := 1.0;
         Series_Multiply_X (C, X, E);
         Series_Multiply (C, [0.0, 1.0], P, E);
         Check (X = P, "multiply_x equals multiply by T_1");
      end;
   end Edge_Cases;

   package F64 is new Tests (Long_Float, "f64", "");
   package F32 is new Tests (Float, "f32", "_f32");

   procedure Test_F64 (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      F64.Replay_Algebra;
      F64.Product_Of_Values;
      F64.Replay_Monomial;
   end Test_F64;

   procedure Test_F32 (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      F32.Replay_Algebra;
      F32.Product_Of_Values;
      F32.Replay_Monomial;
   end Test_F32;

   procedure Test_Edges (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Edge_Cases;
   end Test_Edges;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Caller.Create ("Algebra replay, f64", Test_F64'Access));
      Result.Add_Test (Caller.Create ("Algebra replay, f32", Test_F32'Access));
      Result.Add_Test (Caller.Create ("Algebra edge cases", Test_Edges'Access));
      return Result;
   end Suite;
end Test_Algebra;
