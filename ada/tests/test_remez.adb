with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Ricemath_Cheb;                          use Ricemath_Cheb;
with Ricemath_Cheb.Remez;

package body Test_Remez is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;

   package Caller is new AUnit.Test_Caller (Fixture);
   package Fn renames Ada.Numerics.Long_Elementary_Functions;

   --  The power of the monomial row: x^Power.
   Power : Long_Float := 1.0;

   function Exp_F (X : Long_Float) return Long_Float;
   function Exp_Rel_W (X : Long_Float) return Long_Float;
   function Sin_F (X : Long_Float) return Long_Float;
   function Abs_F (X : Long_Float) return Long_Float;
   function Mono_F (X : Long_Float) return Long_Float;
   function Zero_W (X : Long_Float) return Long_Float;
   function Nan_F (X : Long_Float) return Long_Float;
   function One_W (X : Long_Float) return Long_Float;

   function Exp_F (X : Long_Float) return Long_Float is (Fn.Exp (X));
   function Exp_Rel_W (X : Long_Float) return Long_Float is (Fn.Exp (-X));
   function Sin_F (X : Long_Float) return Long_Float is (Fn.Sin (X));
   function Abs_F (X : Long_Float) return Long_Float is (abs X);
   function Mono_F (X : Long_Float) return Long_Float is (X ** Natural (Power));
   function Zero_W (X : Long_Float) return Long_Float is (0.0 * X);
   function One_W (X : Long_Float) return Long_Float is (1.0 + 0.0 * X);
   function Nan_F (X : Long_Float) return Long_Float
   is (if X > 0.5 then Long_Float'Last * 2.0 else X);

   package R_Exp is new Ricemath_Cheb.Remez (Long_Float, Exp_F, Exp_Rel_W);
   package R_Sin is new Ricemath_Cheb.Remez (Long_Float, Sin_F, One_W);
   package R_Abs is new Ricemath_Cheb.Remez (Long_Float, Abs_F, One_W);
   package R_Mono is new Ricemath_Cheb.Remez (Long_Float, Mono_F, One_W);
   package R_Zero is new Ricemath_Cheb.Remez (Long_Float, Exp_F, Zero_W);
   package R_Nan is new Ricemath_Cheb.Remez (Long_Float, Nan_F, One_W);

   procedure Check (Ok : Boolean; Text : String);
   function Num (S : String) return Long_Float;
   function Bound (S : String) return Long_Float;
   function Field (Line : String; N : Positive) return String;
   procedure Replay_Rows;
   procedure Test_Rows (T : in out Fixture);
   procedure Test_Abs (T : in out Fixture);
   procedure Test_Invalid (T : in out Fixture);

   procedure Check (Ok : Boolean; Text : String) is
   begin
      AUnit.Assertions.Assert (Ok, Text);
   end Check;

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

   function Bound (S : String) return Long_Float
   is (if S = "pi" then Ada.Numerics.Pi
       elsif S = "pi/2" then Ada.Numerics.Pi / 2.0
       else Num (S));

   --  Field N of a line with tab separators.
   function Field (Line : String; N : Positive) return String is
      First : Positive := Line'First;
      Count : Positive := 1;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            if Count = N then
               return Line (First .. I - 1);
            end if;
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      return Line (First .. Line'Last);
   end Field;

   procedure Replay_Rows is
      File : Ada.Text_IO.File_Type;
      Rows : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "tests/data/remez.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line   : constant String := Ada.Text_IO.Get_Line (File);
            Name   : constant String :=
              (if Line'Length > 0 then Field (Line, 1) else "");
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               declare
                  A       : constant Long_Float := Bound (Field (Line, 2));
                  B       : constant Long_Float := Bound (Field (Line, 3));
                  N       : constant Natural := Natural'Value (Field (Line, 4));
                  E_Ref   : constant Long_Float := Num (Field (Line, 5));
                  Coefs   : constant String := Field (Line, 6);
                  C       : R_Exp.Vector (0 .. N) := [others => 0.0];
                  Work    : R_Exp.Vector (0 .. 7 * (N + 2) + 1) := [others => 0.0];
                  Summary : R_Exp.Minimax_Result;
                  Res     : Error;
                  Slack   : constant Long_Float := 1.0E-8 * E_Ref + 5.0E-14;
                  First   : Positive := Coefs'First;
                  K       : Natural := 0;
               begin
                  Power := Long_Float (N + 1);
                  if Name = "exp" then
                     R_Exp.Minimax (A, B, N, (Tol => 1.0E-8, Max_Iter => 60), C, Work, Summary, Res);
                  elsif Name = "exp_rel" then
                     R_Exp.Minimax_Weighted (A, B, N, (Tol => 1.0E-8, Max_Iter => 60), C, Work, Summary, Res);
                  elsif Name = "sin" then
                     R_Sin.Minimax (A, B, N, (Tol => 1.0E-8, Max_Iter => 60), C, Work, Summary, Res);
                  elsif Name = "abs" then
                     R_Abs.Minimax (A, B, N, (Tol => 1.0E-8, Max_Iter => 60), C, Work, Summary, Res);
                  else
                     R_Mono.Minimax (A, B, N, (Tol => 1.0E-8, Max_Iter => 60), C, Work, Summary, Res);
                  end if;
                  Check (Res.Kind = Ok, Line & ": error " & Display (Res));
                  Check
                    (Summary.Levelled_Error <= E_Ref + Slack
                     and then Summary.Max_Error >= E_Ref - Slack
                     and then abs (Summary.Levelled_Error - E_Ref)
                              <= 2.0E-8 * E_Ref + 5.0E-14,
                     Line & ": errors");
                  if Coefs'Length > 0 then
                     for I in Coefs'Range loop
                        if Coefs (I) = ',' or else I = Coefs'Last then
                           declare
                              Last : constant Natural :=
                                (if Coefs (I) = ',' then I - 1 else I);
                           begin
                              Check
                                (abs (C (K) - Num (Coefs (First .. Last)))
                                 <= 1.0E-7 * E_Ref + 5.0E-14,
                                 Line & ": coefficient" & Natural'Image (K));
                           end;
                           K := K + 1;
                           First := I + 1;
                        end if;
                     end loop;
                  end if;
                  Rows := Rows + 1;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Check (Rows = 29, "29 rows, got" & Natural'Image (Rows));
   end Replay_Rows;

   procedure Test_Rows (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Replay_Rows;
   end Test_Rows;

   procedure Test_Abs (T : in out Fixture) is
      pragma Unreferenced (T);
      C       : R_Abs.Vector (0 .. 2) := [others => 0.0];
      Work    : R_Abs.Vector (0 .. 29) := [others => 0.0];
      Summary : R_Abs.Minimax_Result;
      Res     : Error;
      Len     : Natural;
   begin
      R_Abs.Minimax_Work_Len (2, Len, Res);
      Check (Res.Kind = Ok and then Len = 30, "work length of degree 2");
      R_Abs.Minimax (-1.0, 1.0, 2, (Tol => 1.0E-9, Max_Iter => 60), C, Work, Summary, Res);
      Check (Res.Kind = Ok, "abs: " & Display (Res));
      Check (abs (Summary.Levelled_Error - 0.125) < 1.0E-9, "abs: E = 1/8");
      Check (abs (C (0) - 0.625) < 1.0E-8 and then abs (C (2) - 0.5) < 1.0E-8, "abs: coefficients");
   end Test_Abs;

   procedure Test_Invalid (T : in out Fixture) is
      pragma Unreferenced (T);
      C       : R_Exp.Vector (0 .. 2) := [others => 0.0];
      Work    : R_Exp.Vector (0 .. 99) := [others => 0.0];
      Summary : R_Exp.Minimax_Result;
      Res     : Error;
      Len     : Natural;
      C4      : R_Exp.Vector (0 .. 50) := [others => 0.0];
   begin
      R_Exp.Minimax_Work_Len (51, Len, Res);
      Check (Res.Kind = Too_Large and then Len = 0, "work length of degree 51");
      R_Exp.Minimax (0.0, 1.0, 51, (others => <>), C4, Work, Summary, Res);
      Check (Res.Kind = Too_Large, "degree 51");
      R_Exp.Minimax (1.0, 1.0, 2, (others => <>), C, Work, Summary, Res);
      Check (Res.Kind = Invalid_Input, "b = a");
      R_Exp.Minimax (0.0, 1.0, 2, (Tol => 0.0, Max_Iter => 5), C, Work, Summary, Res);
      Check (Res.Kind = Invalid_Input, "tol = 0");
      R_Exp.Minimax (0.0, 1.0, 2, (Tol => 1.0E-3, Max_Iter => 0), C, Work, Summary, Res);
      Check (Res.Kind = Invalid_Input, "max_iter = 0");
      R_Exp.Minimax (0.0, 1.0, 3, (others => <>), C, Work, Summary, Res);
      Check (Res.Kind = Length_Mismatch, "coeffs length");
      R_Exp.Minimax (0.0, 1.0, 2, (others => <>), C, Work (0 .. 4), Summary, Res);
      Check (Res.Kind = Slice_Too_Short, "work length");
      Check (C (0) = 0.0 and then C (1) = 0.0 and then C (2) = 0.0, "coeffs unchanged on error");
      R_Nan.Minimax (0.0, 1.0, 2, (others => <>), C, Work, Summary, Res);
      Check (Res.Kind = Invalid_Input, "f not finite");
      R_Zero.Minimax_Weighted (0.0, 1.0, 2, (others => <>), C, Work, Summary, Res);
      Check (Res.Kind = Invalid_Input, "w = 0");
   end Test_Invalid;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Caller.Create ("Remez replay of remez.tsv", Test_Rows'Access));
      Result.Add_Test (Caller.Create ("Remez abs, degree 2", Test_Abs'Access));
      Result.Add_Test (Caller.Create ("Remez invalid input", Test_Invalid'Access));
      return Result;
   end Suite;
end Test_Remez;
