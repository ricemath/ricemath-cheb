with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;      use AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Ricemath_Cheb;         use Ricemath_Cheb;
with Ricemath_Cheb.Fast;
with Ricemath_Cheb.Roots;

--  The fast transforms, roots and series_extrema, replayed on the reference data of
--  the repository (Given / When / Then in the comments). The helpers have no spec.
pragma Style_Checks ("-s");

package body Test_Fast_Roots is
   use type Ricemath_Cheb.Names.Bounded_String;

   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   package Caller is new AUnit.Test_Caller (Fixture);
   type Fields is array (1 .. 13) of Unbounded_String;

   procedure Test_F64 (T : in out Fixture);
   procedure Test_F32 (T : in out Fixture);
   procedure Test_Errors (T : in out Fixture);

   function Split (S : String) return Fields is
      F     : Fields := [others => Null_Unbounded_String];
      Start : Positive := S'First;
      K     : Positive := 1;
   begin
      for I in S'Range loop
         if S (I) = ASCII.HT then
            F (K) := To_Unbounded_String (S (Start .. I - 1));
            Start := I + 1;
            K := K + 1;
         end if;
      end loop;
      F (K) := To_Unbounded_String (S (Start .. S'Last));
      return F;
   end Split;

   function List (S : String) return Natural is
      N : Natural := 1;
   begin
      for C of S loop
         N := N + (if C = ',' then 1 else 0);
      end loop;
      return N;
   end List;

   function Item (S : String; K : Positive) return Long_Float is
      Start : Positive := S'First;
      Count : Positive := 1;
   begin
      for I in S'First .. S'Last + 1 loop
         if I = S'Last + 1 or else S (I) = ',' then
            if Count = K then
               return Long_Float'Value (S (Start .. I - 1));
            end if;
            Count := Count + 1;
            Start := I + 1;
         end if;
      end loop;
      return 0.0;
   end Item;

   function Num (F : Fields; K : Positive) return Long_Float
   is (Long_Float'Value (To_String (F (K))));

   --  The data lines of a reference file: no comment, and not the header line.
   function Is_Data (Line : String) return Boolean
   is (Line'Length > 0
       and then Line (Line'First) /= '#'
       and then Line (Line'First) /= ASCII.HT);

   generic
      type Real is digits <>;
      Suffix : String;
   package Replay is
      procedure Run;
      procedure Errors;
   end Replay;

   package body Replay is
      package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
      package F is new Ricemath_Cheb.Fast (Real);
      package R is new Ricemath_Cheb.Roots (Real);
      subtype Vector is F.Vector;
      Eps : constant Long_Float := Long_Float (Real'Model_Epsilon);
      E   : Error;

      function Vec (S : String) return Vector is
         V : Vector (0 .. List (S) - 1);
      begin
         for K in V'Range loop
            V (K) := Real (Item (S, K + 1));
         end loop;
         return V;
      end Vec;

      function Vec_R (S : String) return R.Vector is
         V : R.Vector (0 .. List (S) - 1);
      begin
         for K in V'Range loop
            V (K) := Real (Item (S, K + 1));
         end loop;
         return V;
      end Vec_R;

      procedure Each
        (Path, Header : String;
         Body_Of      : access procedure (X : Fields; L : String))
      is
         File : Ada.Text_IO.File_Type;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Is_Data (Line) then
                  declare
                     X : constant Fields := Split (Line);
                  begin
                     if To_String (X (1)) /= Header then
                        Body_Of (X, Line);
                     end if;
                  end;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
      end Each;

      Rows : Natural := 0;

      --  Given the rows of coeffs.tsv, when the fast transforms run, then each value is
      --  within the bound of the row.
      procedure Coeff_Row (X : Fields; L : String) is
         First : constant Boolean := To_String (X (4)) = "first";
         V     : constant Vector := Vec (To_String (X (6)));
         C     : constant Vector := Vec (To_String (X (7)));
         S     : constant Long_Float := Long_Float (Fn.Sqrt (Real (V'Length)));
         Bc    : constant Long_Float := 256.0 * Eps * Num (X, 8) * S * S;
         Bv    : constant Long_Float := 256.0 * Eps * Num (X, 9) * S * S;
         Got   : Vector (V'Range);
         Work  : Vector (0 .. 40 * V'Length + 16);
         Len   : Size_Type;
      begin
         F.Work_Length (Size_Type (V'Length), Len, E);
         Assert (E.Kind = Ok and then Len <= Work'Length, "work length: " & L);
         if First then
            F.Values_First_To_Coeffs_Fast (V, Got, Work, E);
         else
            F.Values_To_Coeffs_Fast (V, Got, Work, E);
         end if;
         Assert (E.Kind = Ok, "values to coeffs fast: " & L);
         for K in V'Range loop
            Assert (abs (Long_Float (Got (K)) - Long_Float (C (K))) <= Bc,
                    "coeff: " & L);
         end loop;
         if First then
            F.Coeffs_To_Values_First_Fast (C, Got, Work, E);
         else
            F.Coeffs_To_Values_Fast (C, Got, Work, E);
         end if;
         Assert (E.Kind = Ok, "coeffs to values fast: " & L);
         for K in V'Range loop
            Assert (abs (Long_Float (Got (K)) - Long_Float (V (K))) <= Bv,
                    "value: " & L);
         end loop;
         Rows := Rows + 1;
      end Coeff_Row;

      --  Given the rows of roots.tsv, when roots runs, then the count is exact and each
      --  root is within k * unit of the oracle.
      procedure Root_Row (X : Fields; L : String) is
         C     : constant R.Vector := Vec_R (To_String (X (4)));
         Want  : constant Natural := Natural (Num (X, 6));
         Units : constant String := To_String (X (8));
         Roots : R.Vector (0 .. 300) := [others => 0.0];
         Work  : constant R.Vector (0 .. 70_000) := [others => 0.0];
         Count : Size_Type;
      begin
         if To_String (X (10)) /= "-" then
            return;
         end if;
         R.Roots
           (Real (Num (X, 2)), Real (Num (X, 3)), C, Roots, Work, Count, E);
         Assert (E.Kind = Ok, "roots: " & L);
         Assert (Natural (Count) = Want, "root count: " & L);
         for K in 1 .. Want loop
            Assert
              (abs (Long_Float (Roots (K - 1)) - Item (To_String (X (7)), K))
               <= Num (X, 9) * Item (Units, K) * 4.0,
               "root: " & L);
         end loop;
         Rows := Rows + 1;
      end Root_Row;

      --  Given the rows of extrema.tsv, when series_extrema runs, then the values are
      --  within the bound of the row and the places too when the row checks them.
      procedure Extrema_Data (X : Fields; L : String) is
         C     : constant R.Vector := Vec_R (To_String (X (4)));
         O     : constant String := To_String (X (6));
         Vb    : constant Long_Float := Num (X, 8);
         Pb    : constant Long_Float := Num (X, 9);
         Work  : R.Vector (0 .. C'Length + 70_000);
         Got   : R.Extrema_Array;
      begin
         R.Series_Extrema
           (Real (Num (X, 2)), Real (Num (X, 3)), C, Work, Got, E);
         Assert (E.Kind = Ok, "extrema: " & L);
         Assert (abs (Long_Float (Got (1)) - Item (O, 2)) <= Vb, "min: " & L);
         Assert (abs (Long_Float (Got (3)) - Item (O, 4)) <= Vb, "max: " & L);
         if To_String (X (10)) = "True" then
            Assert (abs (Long_Float (Got (0)) - Item (O, 1)) <= Pb, "t_min: " & L);
            Assert (abs (Long_Float (Got (2)) - Item (O, 3)) <= Pb, "t_max: " & L);
         end if;
         Rows := Rows + 1;
      end Extrema_Data;

      --  The rows of an error (empty coefficients, or an error name in the oracle column)
      --  are covered by Errors, not by the replay.
      procedure Extrema_Row (X : Fields; L : String) is
      begin
         if Length (X (4)) > 0 and then Index (X (6), ":") = 0 then
            Extrema_Data (X, L);
         end if;
      end Extrema_Row;

      procedure Run is
      begin
         Rows := 0;
         Each ("tests/fixtures/coeffs" & Suffix & ".tsv", "function", Coeff_Row'Access);
         Assert (Rows = 64, "all coeffs rows replayed");
         Rows := 0;
         Each ("tests/fixtures/roots" & Suffix & ".tsv", "set", Root_Row'Access);
         Assert (Rows >= 10, "roots rows replayed");
         Rows := 0;
         Each ("tests/data/extrema" & Suffix & ".tsv", "op", Extrema_Row'Access);
         Assert (Rows >= 30, "extrema rows replayed");
      end Run;

      --  Given an invalid input, when a new function is called, then the error is the
      --  Rust error and the output does not change.
      procedure Errors is
         Big  : Real := Real'Last;
         Nan  : Real;
         Out2 : Vector (0 .. 1) := [others => 7.0];
         Out1 : Vector (0 .. 0) := [others => 7.0];
         W    : Vector (0 .. 63) := [others => 0.0];
         WR   : R.Vector (0 .. 63) := [others => 0.0];
         Tiny : Vector (0 .. 3) := [others => 0.0];
         TinyR : R.Vector (0 .. 3) := [others => 0.0];
         Rt   : R.Vector (0 .. 3) := [others => 7.0];
         Count : Size_Type;
         Ext  : R.Extrema_Array;
         Len  : Size_Type;
         Nil  : constant Vector (1 .. 0) := [others => 0.0];
         NilR : constant R.Vector (1 .. 0) := [others => 0.0];
      begin
         pragma Warnings (Off, Big);
         Nan := Big + Big;
         F.Values_To_Coeffs_Fast (Nil, Out2 (1 .. 0), W, E);
         Assert (E = (Empty_Slice, Name ("input")), "fast empty");
         F.Values_To_Coeffs_Fast ([1.0, Nan], Out2, W, E);
         Assert (E.Kind = Invalid_Input and then E.Input_Name = Name ("values")
                 and then Out2 (0) = 7.0, "fast not finite values");
         F.Coeffs_To_Values_First_Fast ([1.0, Nan], Out2, W, E);
         Assert (E.Kind = Invalid_Input and then E.Input_Name = Name ("coeffs"),
                 "fast not finite coeffs");
         F.Values_First_To_Coeffs_Fast ([1.0, 2.0], Out1, W, E);
         Assert (E = (Length_Mismatch, Name ("coeffs"), 2, 1), "fast length");
         F.Coeffs_To_Values_Fast ([1.0, 2.0], Out2, Tiny (0 .. 1), E);
         Assert (E.Kind = Slice_Too_Short and then E.Short_Name = Name ("work")
                 and then Out2 (0) = 7.0, "fast short work");
         F.Work_Length (0, Len, E);
         Assert (E.Kind = Empty_Slice, "work length of zero");
         F.Work_Length (2**24 + 1, Len, E);
         Assert (E.Kind = Too_Large, "work length too large");
         R.Roots (-1.0, 1.0, [0.0, 0.0], Rt, WR, Count, E);
         Assert (E.Kind = Invalid_Input and then Rt (0) = 7.0, "roots of zero series");
         R.Roots (-1.0, 1.0, [1.0, Nan], Rt, WR, Count, E);
         Assert (E.Kind = Invalid_Input, "roots not finite");
         R.Roots (-1.0, 1.0, [0.0, 0.0, 1.0], Rt (0 .. 0), WR, Count, E);
         Assert (E.Kind = Slice_Too_Short and then E.Short_Name = Name ("out"),
                 "roots short out");
         R.Roots (-1.0, 1.0, [0.0, 0.0, 1.0], Rt, TinyR (0 .. 2), Count, E);
         Assert (E.Kind = Slice_Too_Short and then E.Short_Name = Name ("work"),
                 "roots short work");
         R.Series_Extrema (-1.0, 1.0, [0.0, 0.0, 1.0], TinyR, Ext, E);
         Assert (E.Kind = Slice_Too_Short and then E.Short_Name = Name ("work"),
                 "extrema short work");
         R.Series_Extrema (-1.0, 1.0, NilR, WR, Ext, E);
         Assert (E.Kind = Empty_Slice, "extrema empty");
      end Errors;
   end Replay;

   procedure Test_F64 (T : in out Fixture) is
      pragma Unreferenced (T);
      package P is new Replay (Long_Float, "");
   begin
      P.Run;
   end Test_F64;

   procedure Test_F32 (T : in out Fixture) is
      pragma Unreferenced (T);
      package P is new Replay (Float, "_f32");
   begin
      P.Run;
   end Test_F32;

   procedure Test_Errors (T : in out Fixture) is
      pragma Unreferenced (T);
      package P is new Replay (Long_Float, "");
   begin
      P.Errors;
   end Test_Errors;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Caller.Create ("Fast, roots, extrema replay f64", Test_F64'Access));
      Result.Add_Test (Caller.Create ("Fast, roots, extrema replay f32", Test_F32'Access));
      Result.Add_Test (Caller.Create ("Fast, roots, extrema errors", Test_Errors'Access));
      return Result;
   end Suite;
end Test_Fast_Roots;
