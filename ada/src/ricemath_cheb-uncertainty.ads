--  Amplitude and phase of a complex value with standard deviations
--  (amplitude_phase of src/uncertainty.rs).
--  The error is the last parameter: Kind = Ok on success. The outputs change only on success.

with Ricemath_Cheb.Transform;

generic
   type Real is digits <>;
package Ricemath_Cheb.Uncertainty with SPARK_Mode => Off is
   --  Float arithmetic does not use SPARK.
   package T is new Ricemath_Cheb.Transform (Real);
   subtype Vector is T.Vector;

   --  Std_Dev has one entry for each sample, or one entry for all samples; each
   --  entry is finite and not negative. Errors of two samples are independent.
   --  The value part equals the plain function (src/uncertainty.rs). Errors, in
   --  order: those of the plain function, Invalid_Input or Length_Mismatch
   --  "std_dev", then Length_Mismatch of the std output. Outputs change only on
   --  success.
   procedure Values_To_Coeffs_U
     (Values, Std_Dev    : Vector;
      Coeffs, Coeffs_Std : in out Vector;
      Result             : out Error);

   procedure Coeffs_To_Values_U
     (Coeffs, Std_Dev    : Vector;
      Values, Values_Std : in out Vector;
      Result             : out Error);

   --  Value and standard deviation of the Clenshaw sum at X.
   procedure Eval_Series_U
     (Coeffs, Std_Dev : Vector;
      X               : Real;
      Value, Std      : in out Real;
      Result          : out Error);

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
