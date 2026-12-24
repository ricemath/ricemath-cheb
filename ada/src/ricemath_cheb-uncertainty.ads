--  Amplitude and phase of a complex value with standard deviations
--  (amplitude_phase of src/uncertainty.rs).
--  The error is the last parameter: Kind = Ok on success. The outputs change only on success.

generic
   type Real is digits <>;
package Ricemath_Cheb.Uncertainty with SPARK_Mode => Off is
   --  Float arithmetic does not use SPARK.

   --  The value is Re + i Im, with independent standard deviations Re_Std and Im_Std.
   --  Amp and Amp_Std have the units of Re. Phase and Phase_Std are in radians;
   --  Phase is in [-pi, pi]. Errors, in order: Invalid_Input "re" unless Re and Im are
   --  finite; Invalid_Input "std_dev" unless both deviations are finite and not
   --  negative; Invalid_Input "amplitude" when Amp <= sqrt (Re_Std^2 + Im_Std^2).
   procedure Amplitude_Phase
     (Re, Re_Std, Im, Im_Std : Real;
      Amp, Amp_Std           : in out Real;
      Phase, Phase_Std       : in out Real;
      Result                 : out Error);
end Ricemath_Cheb.Uncertainty;
