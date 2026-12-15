with Ricemath_Cheb.Clenshaw;

--  Values at Chebyshev points to coefficients and back (src/transform.rs).
--  All routines: the output changes only on success. Errors, in order: the
--  checks of the input (Empty_Slice, Too_Large, Invalid_Input), then
--  Length_Mismatch.

generic
   type Real is digits <>;
package Ricemath_Cheb.Transform with SPARK_Mode => Off is
   --  Float arithmetic does not use SPARK.
   package C is new Ricemath_Cheb.Clenshaw (Real);
   subtype Vector is C.Vector;

   --  Second kind: c_k = (2/m) (-1)^k sum'' f_j cos(pi j k / m), m = n - 1;
   --  c_0 and c_m halved again; n = 1 gives c_0 = f_0. Values and coeffs have
   --  the same units. Errors: "values" (empty, large, not finite),
   --  Length_Mismatch "coeffs".
   procedure Values_To_Coeffs
     (Values : Vector; Coeffs : in out Vector; Result : out Error);

   --  The Clenshaw sum at each second-kind point. Errors: "coeffs" as above,
   --  Length_Mismatch "values".
   procedure Coeffs_To_Values
     (Coeffs : Vector; Values : in out Vector; Result : out Error);

   --  First kind: c_k = (2/n) (-1)^k sum f_j cos(pi k (2j+1) / (2n)); c_0
   --  halved. Errors as Values_To_Coeffs.
   procedure Values_First_To_Coeffs
     (Values : Vector; Coeffs : in out Vector; Result : out Error);

   --  The Clenshaw sum at each first-kind point. Errors as Coeffs_To_Values.
   procedure Coeffs_To_Values_First
     (Coeffs : Vector; Values : in out Vector; Result : out Error);
end Ricemath_Cheb.Transform;
