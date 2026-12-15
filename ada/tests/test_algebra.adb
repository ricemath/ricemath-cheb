with Ada.Strings.Fixed;
with Ada.Numerics.Long_Elementary_Functions;
use Ada.Numerics.Long_Elementary_Functions;
with Ada.Strings.Unbounded;                  use Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Ricemath_Cheb;                          use Ricemath_Cheb;
with Ricemath_Cheb.Algebra;
with Ricemath_Cheb.Eigen;

package body Test_Algebra is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;

   package Caller is new AUnit.Test_Caller (Fixture);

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

   function Rows (Path : String; Header : Boolean) return Fields is
      All_Rows : constant Fields := Rows (Path, "");
   begin
      return All_Rows (All_Rows'First + Boolean'Pos (Header) .. All_Rows'Last);
   end Rows;

   generic
      type Real is digits <>;
      Label : String;
      Suffix : String;
   procedure Replay;

   procedure Replay is
      package A is new Ricemath_Cheb.Algebra (Real);
      use A;

      procedure Eigen_Cases;
      function List (S : String) return Vector;
      procedure Close
        (At_Row : String; Y : Vector; O, Unit : String; K : Long_Float);
      procedure Expect (E : Error; Kind, Name, At_Row : String);
      procedure Replay_Algebra;
      procedure Replay_Monomial;
      procedure Edge_Cases;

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
      procedure Close
        (At_Row : String; Y : Vector; O, Unit : String; K : Long_Float)
      is
         Want  : constant Fields := Split (O, ',');
         Units : constant Fields := Split (Unit, ',');
      begin
         Check (Y'Length = Want'Length, At_Row & ": length");
         for I in Y'Range loop
            Check
              (abs (Long_Float (Y (I)) - Num (To_String (Want (I + 1))))
               <= K
                  * Num
                      (To_String
                         (Units (if Units'Length = 1 then 1 else I + 1))),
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
      Large : Vector (0 .. Natural (Max_Len)) := [others => 0.0];
      Z     : Vector (0 .. 0) := [0.0];
      Z2    : Vector (0 .. 1) := [0.0, 0.0];
      E     : Error;

      --  The fixture rows of series_add and series_multiply, and the error cases.
      procedure Replay_Algebra is
         Adds : Natural := 0;
      begin
         for Row of
           Rows ("tests/fixtures/algebra" & Suffix & ".tsv", "op" & ASCII.HT)
         loop
            declare
               F   : constant Fields := Split (To_String (Row), ASCII.HT);
               Y   : Vector (0 .. Natural'Value (To_String (F (5))) - 1) :=
                 [others => 0.0];
               Tag : constant String :=
                 Label & " " & To_String (F (1)) & " " & To_String (F (2));
            begin
               if To_String (F (1)) = "add" then
                  Series_Add
                    (List (To_String (F (3))), List (To_String (F (4))), Y, E);
                  Adds := Adds + 1;
               else
                  Series_Multiply
                    (List (To_String (F (3))), List (To_String (F (4))), Y, E);
               end if;
               Check (E.Kind = Ok, Tag & ": error " & Kind_Name (E));
               Close
                 (Tag,
                  Y,
                  To_String (F (6)),
                  To_String (F (7)),
                  Num (To_String (F (8))));
            end;
         end loop;
         Check (Adds = 6, Label & ": row counts");
         Series_Add (Empty, One, Z, E);
         Expect (E, "EmptySlice", "a", "add empty a");
         Series_Add (One, Empty, Z, E);
         Expect (E, "EmptySlice", "b", "add empty b");
         Series_Add ([Real'Invalid_Value], One, Z, E);
         Expect (E, "InvalidInput", "a", "add NaN a");
         Series_Multiply (One, [1.0, Real'Invalid_Value], Z2, E);
         Expect (E, "InvalidInput", "b", "multiply NaN b");
         Series_Add ([1.0, 1.0], One, Z, E);
         Expect (E, "LengthMismatch", "out", "add out length");
         Check (Z (0) = 0.0, "add: out unchanged on error");
         Series_Multiply (One, One, Z2 (1 .. 0), E);
         Expect (E, "EmptySlice", "out", "multiply empty out");
         Series_Multiply (One, One, Large, E);
         Expect (E, "TooLarge", "out", "multiply large out");
      end Replay_Algebra;

      --  Replay of tests/data/monomial*.tsv, with the checks of tests/monomial.rs.
      procedure Replay_Monomial is
         Count : Natural := 0;
      begin
         for Row of Rows ("tests/data/monomial" & Suffix & ".tsv", "") loop
            declare
               F   : constant Fields := Split (To_String (Row), ASCII.HT);
               Op  : constant String := To_String (F (1));
               Bad : constant Boolean := To_String (F (2)) = "error";
               Av  : constant Vector :=
                 (if not Bad
                  then List (To_String (F (2)))
                  elsif To_String (F (3)) = "empty"
                  then Vector'(1 .. 0 => 0.0)
                  else [Real'Invalid_Value]);
               Ny  : constant Natural :=
                 (if Bad then 2 else Split (To_String (F (3)), ',')'Length);
               Nw  : constant Natural :=
                 (if Bad then 2 else 2 * Av'Length + 1);
               Y   : Vector (0 .. Ny - 1) :=
                 [others => (if Bad then 1.0 else 0.0)];
               W   : Vector (0 .. Nw - 1) := [others => 1.0];
               Tag : constant String := Label & " " & Op;
            begin
               if Op = "series_multiply_x" then
                  Series_Multiply_X (Av, Y, E);
               elsif Op = "series_from_monomial" then
                  Series_From_Monomial (Av, Y, E);
               else
                  Series_To_Monomial (Av, Y, W, E);
               end if;
               if Bad then
                  Expect (E, To_String (F (4)), To_String (F (5)), Tag);
                  Check
                    (Y = [1.0, 1.0] and then W = [1.0, 1.0],
                     Tag & ": changed");
               else
                  Check
                    (E.Kind = Ok and then W (W'Last) = 1.0,
                     Tag & ": " & Kind_Name (E));
                  Close
                    (Tag,
                     Y,
                     To_String (F (3)),
                     To_String (F (4)),
                     Num (To_String (F (5))));
                  Count := Count + 1;
               end if;
            end;
         end loop;
         Check (Count = 27, Label & ": monomial rows" & Count'Image);
      end Replay_Monomial;

      --  Edge cases of tests/monomial.rs: too large, wrong length, short work.
      procedure Edge_Cases is
         Out3 : Vector (0 .. 2) := [others => 7.0];
         Wk   : Vector (0 .. 0) := [8.0];
      begin
         Series_Multiply_X (Large, Out3, E);
         Check (E.Kind = Too_Large, "multiply_x too large");
         Series_From_Monomial (One, Out3, E);
         Check
           (E.Kind = Length_Mismatch and then Out3 = [7.0, 7.0, 7.0],
            "from_monomial length");
         Series_To_Monomial (One, Out3 (0 .. 0), Wk, E);
         Check
           (E.Kind = Slice_Too_Short and then Wk = [8.0], "work too short");
      end Edge_Cases;
      procedure Eigen_Cases is
         package A is new Ricemath_Cheb.Eigen (Real);
         use A;
         subtype Vector is A.Vector;
         procedure Replay_Rows;
         procedure Errors;
         procedure Boundaries;
         procedure Chains;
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
            for Row of
              Rows ("tests/fixtures/eigen" & Suffix & ".tsv", "matrix")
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
                        or else (R (I) = R (I - 1)
                                 and then Im (I) >= Im (I - 1)),
                        Tag & ": sorted");
                  end loop;
                  for I in Refs'Range loop
                     Best := 0;
                     Distance := Long_Float'Last;
                     for J in R'Range loop
                        X := Long_Float (R (J)) - Num (To_String (Refs (I)));
                        Y := Long_Float (Im (J)) - Num (To_String (Ims (I)));
                        D := Sqrt (X * X + Y * Y);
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
            procedure Expect (Kind : Status_Kind; Input : String);
            procedure Expect (Kind : Status_Kind; Input : String) is
            begin
               Check
                 (E.Kind = Kind and then Label_Of (E) = Input,
                  Label & ": error " & Display (E));
               Check (R = [7.0, 7.0] and then Im = R, "outputs preserved");
            end Expect;
         begin
            Hessenberg_Eigenvalues (H, 0, R, Im, E);
            Expect (Empty_Slice, "h");
            Hessenberg_Eigenvalues (H, 257, R, Im, E);
            Expect (Too_Large, "n");
            Check
              (E.Large_Value = 257 and then E.Large_Max = 256,
               "order error detail");
            Hessenberg_Eigenvalues (H (5 .. 7), 2, R, Im, E);
            Expect (Length_Mismatch, "h");
            Check (E.Expected = 4 and then E.Found = 3, "h length detail");
            Hessenberg_Eigenvalues (H, 2, R (7 .. 7), Im, E);
            Expect (Length_Mismatch, "re");
            Hessenberg_Eigenvalues (H, 2, R, Im (7 .. 7), E);
            Expect (Length_Mismatch, "im");
            Check (H = [1.0, 1.0, 1.0, 1.0], "matrix preserved");
            for I in H'Range loop
               H (I) := Real'Invalid_Value;
               Hessenberg_Eigenvalues (H, 2, R, Im, E);
               Expect (Invalid_Input, "h");
               Check
                 (Display (E) = "invalid input h: must be finite",
                  "finite reason");
               H (I) := 1.0;
            end loop;
            for Sign of Vector'[-1.0, 1.0] loop
               H (5) := Sign * (Huge * 2.0);
               Hessenberg_Eigenvalues (H, 2, R, Im, E);
               Expect (Invalid_Input, "h");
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
                           Check
                             (H (3 + I * N + J) = 0.0, "cleared lower band");
                        end loop;
                     end loop;
                  end;
               end loop;
            end loop;
         end Boundaries;
         --  Given Jordan chains and a complex pair, when solved, then retain multiplicity.
         procedure Chains is
            procedure Solve (Input, Want_Re, Want_Im : Vector);
            procedure Solve (Input, Want_Re, Want_Im : Vector) is
               H     : Vector := Input;
               R, Im : Vector (Want_Re'Range);
               E     : Error;
            begin
               Hessenberg_Eigenvalues (H, Size_Type (R'Length), R, Im, E);
               Check
                 (E.Kind = Ok and then R = Want_Re and then Im = Want_Im,
                  "exact roots: " & Display (E));
            end Solve;
            Tiny : constant Real := 2.0**(-100);
         begin
            Solve
              ([1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 1.0],
               [1.0, 1.0, 1.0],
               [0.0, 0.0, 0.0]);
            Solve
              (List ("17,2,3,4,0,1,0,0,0,1,1,0,0,0,1,1"),
               [1.0, 1.0, 1.0, 17.0],
               [0.0, 0.0, 0.0, 0.0]);
            Solve ([0.0, -1.0, 1.0, 0.0], [0.0, 0.0], [-1.0, 1.0]);
            Solve ([1.0, 0.0, 1.0, Tiny], [Tiny, 1.0], [0.0, 0.0]);
            Solve ([-1.0, 0.0, 1.0, -Tiny], [-1.0, -Tiny], [0.0, 0.0]);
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
               Solve ([V], [V], [0.0]);
            end loop;
         end Chains;
      begin
         Replay_Rows;
         Errors;
         Boundaries;
         Chains;
      end Eigen_Cases;
   begin
      Replay_Algebra;
      Replay_Monomial;
      Edge_Cases;
      Eigen_Cases;
   end Replay;

   procedure Replay_F64 is new Replay (Long_Float, "f64", "");
   procedure Replay_F32 is new Replay (Float, "f32", "_f32");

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
      Result.Add_Test (Caller.Create ("Algebra replay, f64", Test_F64'Access));
      Result.Add_Test (Caller.Create ("Algebra replay, f32", Test_F32'Access));
      return Result;
   end Suite;
end Test_Algebra;
