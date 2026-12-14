with Ada.Strings.Bounded;

--  The public constants, types and errors of the crate
--  (src/error.rs, src/lib.rs).

package Ricemath_Cheb
  with SPARK_Mode => On
is
   --  The version of the Rust crate (Cargo.toml).
   Version : constant String := "0.1.1";

   --  A length or an order, as the Rust usize (64 bits).
   type Size_Type is mod 2**64;

   --  The largest slice length that a routine accepts (4097 = 2^12 + 1).
   Max_Len : constant Size_Type := 4097;

   --  The largest matrix order and the largest degree of roots.
   Max_Order : constant Size_Type := 256;

   package Names is new Ada.Strings.Bounded.Generic_Bounded_Length (Max => 64);

   --  One kind for each variant of the Rust Error enum, plus Ok.
   type Status_Kind is
     (Ok,
      Invalid_Input,
      Too_Large,
      Length_Mismatch,
      Slice_Too_Short,
      Empty_Slice,
      No_Convergence);

   --  The error of every routine is a value, not an exception.
   type Error (Kind : Status_Kind := Ok) is record
      case Kind is
         when Ok =>
            null;

         when Invalid_Input =>
            Input_Name   : Names.Bounded_String;
            Input_Reason : Names.Bounded_String;

         when Too_Large =>
            Large_Name  : Names.Bounded_String;
            Large_Value : Size_Type;
            Large_Max   : Size_Type;

         when Length_Mismatch =>
            Mismatch_Name : Names.Bounded_String;
            Expected      : Size_Type;
            Found         : Size_Type;

         when Slice_Too_Short =>
            Short_Name  : Names.Bounded_String;
            Needed      : Size_Type;
            Short_Found : Size_Type;

         when Empty_Slice =>
            Empty_Name : Names.Bounded_String;

         when No_Convergence =>
            Conv_Reason : Names.Bounded_String;
      end case;
   end record;

   function Name (S : String) return Names.Bounded_String
   is (Names.To_Bounded_String (S))
     with SPARK_Mode => Off;
   --  Bounded string conversion does not use SPARK.

   --  The decimal text of V, with no leading space.
   function Image (V : Size_Type) return String;

   --  The text of the Rust Display of the error ("" for Ok).
   function Display (E : Error) return String
     with SPARK_Mode => Off;
   --  Bounded string conversion does not use SPARK.

   --  The interval [A, B] of src/interval.rs, generic over the float type.
   generic
      type Real is digits <>;
   --  Float arithmetic does not use SPARK.
   package Interval
     with SPARK_Mode => Off
   is
      type Interval_Type is record
         A : Real;
         B : Real;
      end record;

      --  The unit interval [-1, 1].
      Unit : constant Interval_Type := (A => -1.0, B => 1.0);
   end Interval;
end Ricemath_Cheb;
