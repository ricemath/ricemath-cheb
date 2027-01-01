with Ricemath_Cheb.Transform;

--  Fixed-length construction, the quotient and the composition of Chebyshev series.
--  Methods: src/construct.rs.
--  Each routine samples at the n points of the second kind and calls Values_To_Coeffs.
--  The error is the last parameter: Kind = Ok on success. Coeffs changes only on success.

generic
   type Real is digits <>;
package Ricemath_Cheb.Construct with SPARK_Mode => Off is
   --  Float arithmetic does not use SPARK.
   package T is new Ricemath_Cheb.Transform (Real);
   subtype Vector is T.Vector;

   --  Samples F at Coeffs'Length second-kind points on [A, B]. For one
   --  coefficient, samples the midpoint. F takes the units of [A, B].
   --  Work needs Coeffs'Length entries; later entries stay unchanged.
   --  Errors before F: Invalid_Input for the interval, Empty_Slice or
   --  Too_Large "coeffs", Slice_Too_Short "work". A nonfinite sample gives
   --  Invalid_Input "f" and leaves Coeffs unchanged.
   generic
      with function F (X : Real) return Real;
   procedure From_Fn
     (A, B   : Real;
      Coeffs : in out Vector;
      Work   : in out Vector;
      Result : out Error);

   --  Coeffs = the interpolant of a(x) / b(x), n = Coeffs'Length. Units: those of A
   --  divided by those of B. Work'Length >= 2 n. Errors, in order: Invalid_Input,
   --  Empty_Slice or Too_Large for "a" and "b"; Empty_Slice or Too_Large "coeffs";
   --  Slice_Too_Short "work"; Invalid_Input "b" at a sample with b = 0 or a quotient
   --  that is not finite.
   procedure Series_Quotient
     (A, B   : Vector;
      Coeffs : in out Vector;
      Work   : in out Vector;
      Result : out Error);

   --  Coeffs = the interpolant of f(g(x)). Units: those of F. Errors as
   --  Series_Quotient, then Invalid_Input "g" at a sample with |g| > 1.
   procedure Series_Compose
     (F, G   : Vector;
      Coeffs : in out Vector;
      Work   : in out Vector;
      Result : out Error);
end Ricemath_Cheb.Construct;
