with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;      use AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Ricemath_Cheb;         use Ricemath_Cheb;
with Ricemath_Cheb.Adaptive;

--  The helper subprograms of this body have no separate specification by design.
pragma Style_Checks ("-s");

package body Test_Transform is
   --  Makes the "=" of the bounded names visible (Name returns Names.Bounded_String).
   use type Ricemath_Cheb.Names.Bounded_String;

   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   package Caller is new AUnit.Test_Caller (Fixture);
   type Fields is array (1 .. 13) of Unbounded_String;

   procedure Test_F64 (T : in out Fixture);
   procedure Test_F32 (T : in out Fixture);

   --  The text of the tab separated fields of one fixture line.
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

   --  The numbers of a comma list, as Long_Float.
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

   generic
      type Real is digits <>;
      Suffix : String;
   package Replay is
      procedure Run;
   end Replay;

   package body Replay is
      Which : Unbounded_String;
      package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

      --  The test functions of tests/common/mod.rs, in the same order.
      function Func (X : Real) return Real is
         W : constant String := To_String (Which);
      begin
         if W = "const3" then
            return X * 0.0 + 3.0;
         elsif W = "line" then
            return 2.0 * X - 1.0;
         elsif W = "poly5" then
            return ((X * X - 2.0) * X * X + 0.5) * X;
         elsif W = "exp" then
            return Fn.Exp (X);
         elsif W = "runge" then
            return 1.0 / (1.0 + 25.0 * X * X);
         elsif W = "nearpole" then
            return 1.0 / (1.0625 - X);
         elsif W = "abs" then
            return abs X;
         end if;
         return Fn.Sin (6.0 * X);
      end Func;

      package A is new Ricemath_Cheb.Adaptive (Real, Func);
      subtype Vector is A.Vector;
      use type A.Vector;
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

      --  The series meets the bound of the row at each check point.
      procedure Points (F : Fields; C : Vector; Line : String) is
         Ts    : constant String := To_String (F (9));
         Fts   : constant String := To_String (F (10));
         Bound : constant Long_Float := Long_Float'Value (To_String (F (11)));
         Value : Real := 0.0;
      begin
         for K in 1 .. List (Ts) loop
            A.T.C.Eval_Series_On
              (Real (Long_Float'Value (To_String (F (2)))),
               Real (Long_Float'Value (To_String (F (3)))),
               C, Real (Item (Ts, K)), Value, E);
            Assert (E.Kind = Ok, "eval: " & Line);
            Assert
              (abs (Long_Float (Value) - Item (Fts, K)) <= Bound,
               "series value: " & Line);
         end loop;
      end Points;

      --  Given the rows of coeffs.tsv, when both transforms run, then each
      --  value is within the bound of the row (k * eps * scale * sqrt n).
      procedure Coefficients is
         File  : Ada.Text_IO.File_Type;
         Count : Natural := 0;
      begin
         Ada.Text_IO.Open
           (File, Ada.Text_IO.In_File, "tests/fixtures/coeffs" & Suffix & ".tsv");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Line'Length > 0
                 and then Line (Line'First) /= '#'
                 and then Line (Line'First .. Line'First + 7) /= "function"
               then
                  declare
                     F      : constant Fields := Split (Line);
                     First  : constant Boolean := To_String (F (4)) = "first";
                     V      : constant Vector := Vec (To_String (F (6)));
                     C      : constant Vector := Vec (To_String (F (7)));
                     S      : constant Long_Float :=
                       Long_Float (Fn.Sqrt (Real (V'Length)));
                     Kvc    : constant Long_Float :=
                       Long_Float'Value (To_String (F (11)));
                     Kcv    : constant Long_Float :=
                       Long_Float'Value (To_String (F (12)));
                     Bc     : constant Long_Float :=
                       Kvc * Eps * Long_Float'Value (To_String (F (8))) * S;
                     Bv     : constant Long_Float :=
                       Kcv * Eps * Long_Float'Value (To_String (F (9))) * S;
                     Got    : Vector (V'Range);
                  begin
                     if First then
                        A.T.Values_First_To_Coeffs (V, Got, E);
                     else
                        A.T.Values_To_Coeffs (V, Got, E);
                     end if;
                     Assert (E.Kind = Ok, "values to coeffs: " & Line);
                     for K in V'Range loop
                        Assert
                          (abs (Long_Float (Got (K)) - Long_Float (C (K)))
                           <= Bc,
                           "coeff: " & Line);
                     end loop;
                     if First then
                        A.T.Coeffs_To_Values_First (C, Got, E);
                     else
                        A.T.Coeffs_To_Values (C, Got, E);
                     end if;
                     Assert (E.Kind = Ok, "coeffs to values: " & Line);
                     for K in V'Range loop
                        Assert
                          (abs (Long_Float (Got (K)) - Long_Float (V (K)))
                           <= Bv,
                           "value: " & Line);
                     end loop;
                     Count := Count + 1;
                  end;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Count = 64, "all coeffs rows replayed");
      end Coefficients;

      --  Port of the Rust test one_point_and_errors.
      procedure Rust_Errors is
         --  The overflow gives an IEEE infinity (not finite): the test wants a non-finite input.
         pragma Suppress (Overflow_Check);
         One : Vector (1 .. 1) := [0.0];
         Two : Vector (1 .. 1) := [0.0];
         Nil : Vector (1 .. 0);
         --  A variable, not a constant: the compiler does not fold the overflow at compile time.
         Big : Real := Real'Last;
         --  Big is read only here: its "could be constant" warning is not wanted.
         pragma Warnings (Off, Big);
         Nan : constant Real := Big * 2.0;
      begin
         A.T.Values_To_Coeffs ([2.0], One, E);
         Assert (E.Kind = Ok and then One (1) = 2.0, "one point second");
         A.T.Values_First_To_Coeffs ([-2.0], One, E);
         Assert (E.Kind = Ok and then One (1) = -2.0, "one point first");
         A.T.Values_To_Coeffs ([1.0, 2.0], Two, E);
         Assert (E = (Length_Mismatch, Name ("coeffs"), 2, 1), "mismatch");
         A.T.Coeffs_To_Values ([Nan], Two, E);
         Assert
           (E.Kind = Invalid_Input and then E.Input_Name = Name ("coeffs"),
            "not finite");
         A.T.Values_To_Coeffs (Nil, Two (1 .. 0), E);
         Assert (E = (Empty_Slice, Name ("values")), "empty");
      end Rust_Errors;

      --  Given the rows of adaptive.tsv, when replayed, then L is in
      --  [l_lo, l_hi] and the series meets the bound at the check points;
      --  an error row gives the error kind and input name.
      procedure Adaptive_Rows is
         File  : Ada.Text_IO.File_Type;
         Count : Natural := 0;
      begin
         Ada.Text_IO.Open
           (File,
            Ada.Text_IO.In_File,
            "tests/fixtures/adaptive" & Suffix & ".tsv");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Line'Length > 0
                 and then Line (Line'First) /= '#'
                 and then Line (Line'First .. Line'First + 7) /= "function"
               then
                  declare
                     F    : constant Fields := Split (Line);
                     Cap  : constant String := To_String (F (5));
                     Slash : constant Natural :=
                       Ada.Strings.Unbounded.Index (F (5), "/");
                     Nc   : constant Positive :=
                       Positive'Value
                         (if Slash > 0
                          then Cap (Cap'First .. Slash - 1) else Cap);
                     Nw   : constant Positive :=
                       Positive'Value
                         (if Slash > 0
                          then Cap (Slash + 1 .. Cap'Last) else Cap);
                     Tol_Text : constant String := To_String (F (4));
                     Tol  : constant Real :=
                       (if Tol_Text = "nan" then Real'Last * 2.0
                        else Real (Long_Float'Value (Tol_Text)));
                     Coef : Vector (1 .. Nc) := [others => 0.0];
                     Work : Vector (1 .. Nw) := [others => 0.0];
                     Len  : Natural;
                     Want : constant String := To_String (F (12));
                  begin
                     Which := F (1);
                     A.From_Fn_Adaptive
                       (Real (Long_Float'Value (To_String (F (2)))),
                        Real (Long_Float'Value (To_String (F (3)))),
                        Tol, Coef, Work, Len, E);
                     if Want = "-" then
                        Assert (E.Kind = Ok, "adaptive: " & Line);
                        Assert
                          (Len >= Natural'Value (To_String (F (7)))
                           and then Len <= Natural'Value (To_String (F (8))),
                           "length:" & Natural'Image (Len) & " " & Line);
                        Assert
                          (Coef (Len + 1 .. Nc) = [1 .. Nc - Len => 0.0],
                           "tail zero: " & Line);
                        Points (F, Coef (1 .. Len), Line);
                     elsif Want = "NoConvergence" then
                        Assert (E.Kind = No_Convergence, "kind: " & Line);
                     else
                        Assert
                          (E.Kind = (if Want = "tol" then Invalid_Input
                                     else Slice_Too_Short),
                           "error kind: " & Line);
                        Assert
                          ((if Want = "tol" then E.Input_Name
                            else E.Short_Name) = Name (Want),
                           "error name: " & Line);
                     end if;
                     Count := Count + 1;
                  end;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Count = (if Suffix = "" then 22 else 19), "adaptive rows");
      end Adaptive_Rows;

      procedure Run is
      begin
         Coefficients;
         Rust_Errors;
         Adaptive_Rows;
      end Run;
   end Replay;

   procedure Test_F64 (T : in out Fixture) is
      pragma Unreferenced (T);
      package R is new Replay (Long_Float, "");
   begin
      R.Run;
   end Test_F64;

   procedure Test_F32 (T : in out Fixture) is
      pragma Unreferenced (T);
      package R is new Replay (Float, "_f32");
   begin
      R.Run;
   end Test_F32;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Caller.Create ("Transform f64", Test_F64'Access));
      Result.Add_Test (Caller.Create ("Transform f32", Test_F32'Access));
      return Result;
   end Suite;
end Test_Transform;
