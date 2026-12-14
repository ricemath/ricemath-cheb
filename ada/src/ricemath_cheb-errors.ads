with Ada.Strings.Bounded;

--  The error of every routine is a value, not an exception.
--  SPARK_Mode is Off: bounded strings and error text are not provable.
package Ricemath_Cheb.Errors
  with SPARK_Mode => Off
is
   package Names is new Ada.Strings.Bounded.Generic_Bounded_Length (Max => 64);

   --  One kind for each variant of the Rust Error enum, plus Ok.
   type Status_Kind is
     (Ok, Invalid_Input, Too_Large, Length_Mismatch, Slice_Too_Short,
      Empty_Slice, No_Convergence);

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
   is (Names.To_Bounded_String (S));

   --  The decimal text of V, with no leading space.
   function Image (V : Size_Type) return String;

   --  The text of the Rust Display of the error ("" for Ok).
   function Display (E : Error) return String;
end Ricemath_Cheb.Errors;
