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
