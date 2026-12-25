with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Cheb.Uncertainty
  with SPARK_Mode => Off
is
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function Finite (X : Real) return Boolean
   is (X = X and then abs X <= Real'Last);

   function Bad (Label, Reason : String) return Error
   is (Kind         => Invalid_Input,
       Input_Name   => Name (Label),
       Input_Reason => Name (Reason));

   Pi : constant Real := Real (3.141592653589793);

   function Check_Std (Std_Dev : Vector; N : Size_Type) return Error;

   function Check_Std (Std_Dev : Vector; N : Size_Type) return Error is
   begin
      if Std_Dev'Length /= 1 and then Size_Type (Std_Dev'Length) /= N then
         return
           (Kind          => Length_Mismatch,
            Mismatch_Name => Name ("std_dev"),
            Expected      => N,
            Found         => Size_Type (Std_Dev'Length));
      end if;
      for S of Std_Dev loop
         if not (Finite (S) and then S >= 0.0) then
            return
              Bad ("std_dev", "every std_dev must be finite and not negative");
         end if;
      end loop;
      return (Kind => Ok);
   end Check_Std;

   function Sd (Std_Dev : Vector; I : Natural) return Real
   is (if Std_Dev'Length = 1
       then Std_Dev (Std_Dev'First)
       else Std_Dev (Std_Dev'First + I));

   procedure Values_To_Coeffs_U
     (Values, Std_Dev    : Vector;
      Coeffs, Coeffs_Std : in out Vector;
      Result             : out Error)
   is
      N                : constant Natural := Values'Length;
      M                : constant Integer := N - 1;
      Plain            : Vector (0 .. Coeffs'Length - 1) := [others => 0.0];
      Out_S            : Vector (0 .. Coeffs'Length - 1) := [others => 0.0];
      S2, Term, Factor : Real;
   begin
      T.Values_To_Coeffs (Values, Plain, Result);
      if Result.Kind /= Ok then
         return;
      end if;
      Result := Check_Std (Std_Dev, Size_Type (N));
      if Result.Kind /= Ok then
         return;
      end if;
      if Coeffs_Std'Length /= N then
         Result :=
           (Kind          => Length_Mismatch,
            Mismatch_Name => Name ("coeffs_std"),
            Expected      => Size_Type (N),
            Found         => Size_Type (Coeffs_Std'Length));
         return;
      end if;
      if N = 1 then
         Out_S (0) := Sd (Std_Dev, 0);
      else
         for K in 0 .. N - 1 loop
            S2 := 0.0;
            for J in 0 .. N - 1 loop
               Term :=
                 Fn.Cos (Pi * Real ((K * J) mod (2 * M)) / Real (M))
                 * (if J = 0 or else J = M then 0.5 else 1.0)
                 * Sd (Std_Dev, J);
               S2 := S2 + Term * Term;
            end loop;
            Factor := 2.0 / Real (M);
            if K = 0 or else K = M then
               Factor := Factor * 0.5;
            end if;
            Out_S (K) := Fn.Sqrt (S2) * Factor;
         end loop;
      end if;
      Coeffs (Coeffs'First .. Coeffs'Last) := Plain;
      Coeffs_Std (Coeffs_Std'First .. Coeffs_Std'Last) := Out_S;
   end Values_To_Coeffs_U;

   procedure Coeffs_To_Values_U
     (Coeffs, Std_Dev    : Vector;
      Values, Values_Std : in out Vector;
      Result             : out Error)
   is
      N        : constant Natural := Coeffs'Length;
      M        : constant Integer := N - 1;
      Plain    : Vector (0 .. Values'Length - 1) := [others => 0.0];
      Out_S    : Vector (0 .. Values'Length - 1) := [others => 0.0];
      S2, Term : Real;
   begin
      T.Coeffs_To_Values (Coeffs, Plain, Result);
      if Result.Kind /= Ok then
         return;
      end if;
      Result := Check_Std (Std_Dev, Size_Type (N));
      if Result.Kind /= Ok then
         return;
      end if;
      if Values_Std'Length /= N then
         Result :=
           (Kind          => Length_Mismatch,
            Mismatch_Name => Name ("values_std"),
            Expected      => Size_Type (N),
            Found         => Size_Type (Values_Std'Length));
         return;
      end if;
      if N = 1 then
         Out_S (0) := Sd (Std_Dev, 0);
      else
         for I in 0 .. N - 1 loop
            S2 := 0.0;
            for K in 0 .. N - 1 loop
               Term :=
                 Fn.Cos (Pi * Real ((I * K) mod (2 * M)) / Real (M))
                 * Sd (Std_Dev, K);
               S2 := S2 + Term * Term;
            end loop;
            Out_S (I) := Fn.Sqrt (S2);
         end loop;
      end if;
      Values (Values'First .. Values'Last) := Plain;
      Values_Std (Values_Std'First .. Values_Std'Last) := Out_S;
   end Coeffs_To_Values_U;

   procedure Eval_Series_U
     (Coeffs, Std_Dev : Vector;
      X               : Real;
      Value, Std      : in out Real;
      Result          : out Error)
   is
      Plain : Real := 0.0;
      Tk    : Real := 1.0;
      Tn    : Real := X;
      Next  : Real;
      S2    : Real := 0.0;
      Term  : Real;
   begin
      T.C.Eval_Series (Coeffs, X, Plain, Result);
      if Result.Kind /= Ok then
         return;
      end if;
      Result := Check_Std (Std_Dev, Size_Type (Coeffs'Length));
      if Result.Kind /= Ok then
         return;
      end if;
      for K in 0 .. Coeffs'Length - 1 loop
         Term := Tk * Sd (Std_Dev, K);
         S2 := S2 + Term * Term;
         Next := 2.0 * X * Tn - Tk;
         Tk := Tn;
         Tn := Next;
      end loop;
      Value := Plain;
      Std := Fn.Sqrt (S2);
   end Eval_Series_U;

   procedure Amplitude_Phase
     (Re, Re_Std, Im, Im_Std : Real;
      Amp, Amp_Std           : in out Real;
      Phase, Phase_Std       : in out Real;
      Result                 : out Error) is
   begin
      if not (Finite (Re) and then Finite (Im)) then
         Result := Bad ("re", "re and im must be finite");
         return;
      end if;
      if not (Finite (Re_Std)
              and then Re_Std >= 0.0
              and then Finite (Im_Std)
              and then Im_Std >= 0.0)
      then
         Result :=
           Bad ("std_dev", "every std_dev must be finite and not negative");
         return;
      end if;
      declare
         A     : constant Real := Fn.Sqrt (Re * Re + Im * Im);
         Noise : constant Real := Fn.Sqrt (Re_Std * Re_Std + Im_Std * Im_Std);
      begin
         if A <= Noise then
            Result := Bad ("amplitude", "zero within its uncertainty");
            return;
         end if;
         declare
            Rs  : constant Real := Re * Re_Std;
            Ims : constant Real := Im * Im_Std;
            Cr  : constant Real := Re * Im_Std;
            Ci  : constant Real := Im * Re_Std;
            Ph  : constant Real :=
              Fn.Arccos (Real'Max (-1.0, Real'Min (1.0, Re / A)));
         begin
            Amp := A;
            Amp_Std := Fn.Sqrt (Rs * Rs + Ims * Ims) / A;
            --  Sign of Im, also for -0.0, as the Rust copysign.
            Phase :=
              (if Im < 0.0 or else Real'Copy_Sign (1.0, Im) < 0.0
               then -Ph
               else Ph);
            Phase_Std := Fn.Sqrt (Cr * Cr + Ci * Ci) / (A * A);
            Result := (Kind => Ok);
         end;
      end;
   end Amplitude_Phase;
end Ricemath_Cheb.Uncertainty;
