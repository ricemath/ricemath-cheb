with Ricemath_Cheb.Clenshaw;

--  The FFT forms of the transforms (src/transform.rs, values_to_coeffs_fast and
--  the three others). The same units and rising node order as Ricemath_Cheb.Transform.
--  The caller gives the work space: at least Work_Length (N) entries. The routines
--  do not allocate. The output changes only on success. Errors, in order:
--  Empty_Slice or Too_Large "input" (more than Fast_Max_Len), Invalid_Input
--  "values" or "coeffs" (not finite), Length_Mismatch of the output, then
--  Slice_Too_Short "work".

generic
   type Real is digits <>;
package Ricemath_Cheb.Fast with SPARK_Mode => Off is
   --  Float arithmetic does not use SPARK.
   package C is new Ricemath_Cheb.Clenshaw (Real);
   subtype Vector is C.Vector;

   --  The largest input of a fast transform (2**24).
   Fast_Max_Len : constant Size_Type := 2**24;

   --  The work entries that any fast transform of N inputs needs.
   --  Errors: Empty_Slice "input" for N = 0, Too_Large "input" above Fast_Max_Len.
   procedure Work_Length
     (N : Size_Type; Length : out Size_Type; Result : out Error);

   --  Second kind: the values at the points cos (j pi / (n - 1)) to coefficients.
   procedure Values_To_Coeffs_Fast
     (Values : Vector;
      Coeffs : in out Vector;
      Work   : in out Vector;
      Result : out Error);

   --  First kind: the values at the points cos ((2 j + 1) pi / (2 n)) to coefficients.
   procedure Values_First_To_Coeffs_Fast
     (Values : Vector;
      Coeffs : in out Vector;
      Work   : in out Vector;
      Result : out Error);

   --  Second kind: the coefficients to the values at the points.
   procedure Coeffs_To_Values_Fast
     (Coeffs : Vector;
      Values : in out Vector;
      Work   : in out Vector;
      Result : out Error);

   --  First kind: the coefficients to the values at the points.
   procedure Coeffs_To_Values_First_Fast
     (Coeffs : Vector;
      Values : in out Vector;
      Work   : in out Vector;
      Result : out Error);
end Ricemath_Cheb.Fast;
