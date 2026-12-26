with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Cheb.Checks; use Ricemath_Cheb.Checks;
with Ricemath_Cheb.Points;

package body Ricemath_Cheb.Remez
  with SPARK_Mode => Off
is
   --  Float arithmetic does not use SPARK.
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package P is new Ricemath_Cheb.Points (Real);

   Grid_Per_Point : constant := 16;
   Golden_Steps   : constant := 36;
   Rounding_Unit  : constant := 16.0;
   Pi             : constant Real := Real (Ada.Numerics.Pi);

   function Bad (Label, Reason : String) return Error
   is (Kind         => Invalid_Input,
       Input_Name   => Name (Label),
       Input_Reason => Name (Reason));

   function Neg (X : Real) return Boolean
   is (Real'Copy_Sign (1.0, X) < 0.0);

   function Alt (I : Natural) return Real
   is (if I mod 2 = 0 then 1.0 else -1.0);

   --  The point K of G grid angles, in rising order.
   function Grid_X (K, G : Natural) return Real;

   function Grid_X (K, G : Natural) return Real is
   begin
      if K = 0 then
         return -1.0;
      elsif K = G then
         return 1.0;
      end if;
      return -Fn.Cos (Pi * Real (K) / Real (G));
   end Grid_X;

   function Check_Degree (Degree : Natural) return Error;

   function Check_Degree (Degree : Natural) return Error is
   begin
      if Degree > Max_Degree then
         return
           (Kind        => Too_Large,
            Large_Name  => Name ("degree"),
            Large_Value => Size_Type (Degree),
            Large_Max   => Size_Type (Max_Degree));
      end if;
      return (Kind => Ok);
   end Check_Degree;

   procedure Minimax_Work_Len
     (Degree : Natural; Length : out Natural; Result : out Error) is
   begin
      Result := Check_Degree (Degree);
      Length := (if Result.Kind = Ok then 7 * (Degree + 2) + 2 else 0);
   end Minimax_Work_Len;

   --  From_Unit of src/interval.rs: the ends are exact.
   function From_Unit (A, B, X : Real) return Real;

   function From_Unit (A, B, X : Real) return Real is
   begin
      if X = -1.0 then
         return A;
      elsif X = 1.0 then
         return B;
      end if;
      return (0.5 * A + 0.5 * B) + T.C.Half_Width (A, B) * X;
   end From_Unit;

   procedure Run
     (A, B     : Real;
      Weighted : Boolean;
      Degree   : Natural;
      Opts     : Options;
      Coeffs   : in out Vector;
      Work     : in out Vector;
      Summary  : out Minimax_Result;
      Result   : out Error);

   procedure Run
     (A, B     : Real;
      Weighted : Boolean;
      Degree   : Natural;
      Opts     : Options;
      Coeffs   : in out Vector;
      Work     : in out Vector;
      Summary  : out Minimax_Result;
      Result   : out Error)
   is
      N        : constant Natural := Degree;
      M        : constant Natural := Degree + 2;
      First    : constant Natural := Work'First;
      --  Offsets of the parts of Work (all of length M, CX and CE of length M + 1).
      X0       : constant Natural := First;
      FV0      : constant Natural := First + M;
      WV0      : constant Natural := First + 2 * M;
      BW0      : constant Natural := First + 3 * M;
      Y0       : constant Natural := First + 4 * M;
      CX0      : constant Natural := First + 5 * M;
      CE0      : constant Natural := First + 6 * M + 1;
      Max_Seen : Real := 0.0;
      Need     : Natural;

      procedure Sample (X : Real; Fx, Wx : out Real; Res : out Error);

      procedure Sample (X : Real; Fx, Wx : out Real; Res : out Error) is
         Tt : constant Real := From_Unit (A, B, X);
      begin
         Wx := 1.0;
         Fx := F (Tt);
         Res := T.C.Check_Finite ("f", Fx);
         if Res.Kind /= Ok then
            return;
         end if;
         if Weighted then
            Wx := W (Tt);
            if not (Wx >= Real'First
                    and then Wx <= Real'Last
                    and then Wx > 0.0)
            then
               Res := Bad ("w", "must be finite and greater than 0");
            end if;
         end if;
      end Sample;

      procedure Sample_Nodes (Res : out Error);

      procedure Sample_Nodes (Res : out Error) is
         Fx, Wx : Real;
      begin
         Res := (Kind => Ok);
         for I in 0 .. M - 1 loop
            Sample (Work (X0 + I), Fx, Wx, Res);
            if Res.Kind /= Ok then
               return;
            end if;
            Work (FV0 + I) := Fx;
            Work (WV0 + I) := Wx;
         end loop;
      end Sample_Nodes;

      --  Solves the reference system. E is the levelled error.
      procedure Solve (E : out Real; Res : out Error);

      procedure Solve (E : out Real; Res : out Error) is
         Prod, Num, Den : Real;
      begin
         Res := (Kind => Ok);
         E := 0.0;
         for I in 0 .. M - 1 loop
            Prod := 1.0;
            for J in 0 .. M - 1 loop
               if J /= I then
                  Prod := Prod * (2.0 * (Work (X0 + I) - Work (X0 + J)));
               end if;
            end loop;
            Work (BW0 + I) := 1.0 / Prod;
         end loop;
         Num := 0.0;
         Den := 0.0;
         for I in 0 .. M - 1 loop
            Num := Num + Work (BW0 + I) * Work (FV0 + I);
            Den := Den + Alt (I) * Work (BW0 + I) / Work (WV0 + I);
         end loop;
         E := Num / Den;
         if not (E >= Real'First and then E <= Real'Last) then
            Res :=
              (Kind        => No_Convergence,
               Conv_Reason => Name ("the reference system is singular"));
            return;
         end if;
         for I in 0 .. N loop
            Work (Y0 + I) := Work (FV0 + I) - Alt (I) * E / Work (WV0 + I);
         end loop;
      end Solve;

      --  The interpolant p at the unit coordinate X.
      function P_At (X : Real) return Real;

      function P_At (X : Real) return Real is
         Last     : constant Real := Work (X0 + N + 1);
         Num, Den : Real := 0.0;
         D, Term  : Real;
      begin
         for I in 0 .. N loop
            D := X - Work (X0 + I);
            if D = 0.0 then
               return Work (Y0 + I);
            end if;
            Term := Work (BW0 + I) * 2.0 * (Work (X0 + I) - Last) / D;
            Num := Num + Term * Work (Y0 + I);
            Den := Den + Term;
         end loop;
         return Num / Den;
      end P_At;

      procedure Error_At (X : Real; Value : out Real; Res : out Error);

      procedure Error_At (X : Real; Value : out Real; Res : out Error) is
         Fx, Wx : Real;
      begin
         Sample (X, Fx, Wx, Res);
         Value := (if Res.Kind = Ok then Wx * (P_At (X) - Fx) else 0.0);
      end Error_At;

      --  The largest S e on [Lo0, Hi0] by a golden section search.
      procedure Refine
        (Lo0, Hi0, S : Real; Xr, Er : out Real; Res : out Error);

      procedure Refine (Lo0, Hi0, S : Real; Xr, Er : out Real; Res : out Error)
      is
         R      : constant Real := 0.6180339887498949;
         Lo     : Real := Lo0;
         Hi     : Real := Hi0;
         Cc, D  : Real;
         Ec, Ed : Real;
      begin
         Xr := 0.0;
         Er := 0.0;
         Cc := Hi - R * (Hi - Lo);
         D := Lo + R * (Hi - Lo);
         Error_At (Cc, Ec, Res);
         if Res.Kind /= Ok then
            return;
         end if;
         Error_At (D, Ed, Res);
         if Res.Kind /= Ok then
            return;
         end if;
         for Step in 1 .. Golden_Steps loop
            if S * Ec > S * Ed then
               Hi := D;
               D := Cc;
               Ed := Ec;
               Cc := Hi - R * (Hi - Lo);
               Error_At (Cc, Ec, Res);
            else
               Lo := Cc;
               Cc := D;
               Ec := Ed;
               D := Lo + R * (Hi - Lo);
               Error_At (D, Ed, Res);
            end if;
            if Res.Kind /= Ok then
               return;
            end if;
         end loop;
         if S * Ec > S * Ed then
            Xr := Cc;
            Er := Ec;
         else
            Xr := D;
            Er := Ed;
         end if;
      end Refine;

      --  Adds a candidate extreme point; keeps at most M with alternating signs.
      procedure Push (Count : in out Natural; X, E : Real);

      procedure Push (Count : in out Natural; X, E : Real) is
      begin
         if abs E > Max_Seen then
            Max_Seen := abs E;
         end if;
         if Count > 0 then
            declare
               Last : constant Real := Work (CE0 + Count - 1);
            begin
               if Neg (Last) = Neg (E) then
                  if abs E > abs Last then
                     Work (CX0 + Count - 1) := X;
                     Work (CE0 + Count - 1) := E;
                  end if;
                  return;
               end if;
            end;
         end if;
         Work (CX0 + Count) := X;
         Work (CE0 + Count) := E;
         Count := Count + 1;
         if Count > M then
            if abs Work (CE0) < abs Work (CE0 + M) then
               for I in 0 .. M - 1 loop
                  Work (CX0 + I) := Work (CX0 + I + 1);
                  Work (CE0 + I) := Work (CE0 + I + 1);
               end loop;
            end if;
            Count := M;
         end if;
      end Push;

      procedure Finish_Run
        (Count : in out Natural; K, G : Natural; E : Real; Res : out Error);

      procedure Finish_Run
        (Count : in out Natural; K, G : Natural; E : Real; Res : out Error)
      is
         X      : constant Real := Grid_X (K, G);
         S      : constant Real := (if Neg (E) then -1.0 else 1.0);
         Xr, Er : Real;
      begin
         Res := (Kind => Ok);
         if K = 0 or else K = G then
            Push (Count, X, E);
            return;
         end if;
         Refine (Grid_X (K - 1, G), Grid_X (K + 1, G), S, Xr, Er, Res);
         if Res.Kind /= Ok then
            return;
         end if;
         if Neg (Er) = Neg (E) and then abs Er > abs E then
            Push (Count, Xr, Er);
         else
            Push (Count, X, E);
         end if;
      end Finish_Run;

      --  Finds the extreme points of the weighted error. Count is their number.
      procedure Search (Count : out Natural; Res : out Error);

      procedure Search (Count : out Natural; Res : out Error) is
         G     : constant Natural := Grid_Per_Point * M;
         Have  : Boolean := False;
         BK    : Natural := 0;
         BE, E : Real := 0.0;
      begin
         Count := 0;
         Max_Seen := 0.0;
         Res := (Kind => Ok);
         for K in 0 .. G loop
            Error_At (Grid_X (K, G), E, Res);
            if Res.Kind /= Ok then
               return;
            end if;
            if not Have then
               BK := K;
               BE := E;
               Have := True;
            elsif Neg (BE) = Neg (E) then
               if abs E > abs BE then
                  BK := K;
                  BE := E;
               end if;
            else
               Finish_Run (Count, BK, G, BE, Res);
               if Res.Kind /= Ok then
                  return;
               end if;
               BK := K;
               BE := E;
            end if;
         end loop;
         if Have then
            Finish_Run (Count, BK, G, BE, Res);
         end if;
      end Search;

      procedure Write_Coeffs (Res : out Error);

      procedure Write_Coeffs (Res : out Error) is
      begin
         for J in 0 .. N loop
            Work (CE0 + J) := P_At (P.Point_Second (J, N + 1));
         end loop;
         T.Values_To_Coeffs
           (Work (CE0 .. CE0 + N),
            Coeffs (Coeffs'First .. Coeffs'First + N),
            Res);
      end Write_Coeffs;

      E, Scale, Level, Max_Error : Real;
      Found                      : Natural;
      Done                       : Boolean;
      Stop                       : Status_Type;
      procedure Validate;

      procedure Validate is
      begin
         Result := Check_Degree (Degree);
         if Result.Kind = Ok then
            Result := T.C.Check_Finite ("a", A);
         end if;
         if Result.Kind = Ok then
            Result := T.C.Check_Finite ("b", B);
         end if;
         if Result.Kind = Ok and then B <= A then
            Result := Bad ("b", "must be greater than a");
         end if;
         if Result.Kind = Ok and then not (T.C.Half_Width (A, B) > 0.0) then
            Result :=
              Bad ("b", "the half width of the interval is 0 in this type");
         end if;
         if Result.Kind = Ok then
            Result := T.C.Check_Finite ("tol", Opts.Tol);
         end if;
         if Result.Kind = Ok and then Opts.Tol <= 0.0 then
            Result := Bad ("tol", "must be greater than 0");
         end if;
         if Result.Kind = Ok and then Opts.Max_Iter = 0 then
            Result := Bad ("max_iter", "must be 1 or more");
         end if;
         if Result.Kind = Ok then
            Result :=
              Check_Len
                ("coeffs", Size_Type (Coeffs'Length), Size_Type (N + 1));
         end if;
         if Result.Kind = Ok then
            Need := 7 * M + 2;
            Result :=
              Check_Min_Len
                ("work", Size_Type (Work'Length), Size_Type (Need));
         end if;
      end Validate;

   begin
      Summary := (others => <>);
      Validate;
      if Result.Kind /= Ok then
         return;
      end if;

      for I in 0 .. M - 1 loop
         if I = 0 then
            Work (X0) := -1.0;
         elsif I = M - 1 then
            Work (X0 + I) := 1.0;
         else
            Work (X0 + I) := -Fn.Cos (Pi * Real (I) / Real (M - 1));
         end if;
      end loop;

      for Iteration in 1 .. Opts.Max_Iter loop
         Sample_Nodes (Result);
         if Result.Kind /= Ok then
            return;
         end if;
         Solve (E, Result);
         if Result.Kind /= Ok then
            return;
         end if;
         E := abs E;
         Search (Found, Result);
         if Result.Kind /= Ok then
            return;
         end if;
         Scale := 0.0;
         for I in 0 .. M - 1 loop
            Scale := Real'Max (Scale, abs (Work (WV0 + I) * Work (FV0 + I)));
         end loop;
         Level := Rounding_Unit * Real'Model_Epsilon * Scale;
         Max_Error := Real'Max (Max_Seen, E);
         Done := True;
         Stop := Converged;
         if Found = M and then Max_Error <= (1.0 + Opts.Tol) * E + Level then
            Stop := Converged;
         elsif Max_Error <= 4.0 * Level then
            Stop := Rounding_Limit;
         else
            Done := False;
         end if;
         if Done then
            Write_Coeffs (Result);
            if Result.Kind = Ok then
               Summary :=
                 (Levelled_Error => E,
                  Max_Error      => Max_Error,
                  Iterations     => Iteration,
                  Status         => Stop);
            end if;
            return;
         end if;
         if Found < M then
            Result :=
              (Kind        => No_Convergence,
               Conv_Reason =>
                 Name
                   ("fewer than degree + 2 alternating extreme points found"));
            return;
         end if;
         for I in 0 .. M - 1 loop
            Work (X0 + I) := Work (CX0 + I);
         end loop;
      end loop;
      Result :=
        (Kind        => No_Convergence,
         Conv_Reason => Name ("iteration limit reached"));
   end Run;

   procedure Minimax
     (A, B    : Real;
      Degree  : Natural;
      Opts    : Options;
      Coeffs  : in out Vector;
      Work    : in out Vector;
      Summary : out Minimax_Result;
      Result  : out Error) is
   begin
      Run (A, B, False, Degree, Opts, Coeffs, Work, Summary, Result);
   end Minimax;

   procedure Minimax_Weighted
     (A, B    : Real;
      Degree  : Natural;
      Opts    : Options;
      Coeffs  : in out Vector;
      Work    : in out Vector;
      Summary : out Minimax_Result;
      Result  : out Error) is
   begin
      Run (A, B, True, Degree, Opts, Coeffs, Work, Summary, Result);
   end Minimax_Weighted;
end Ricemath_Cheb.Remez;
