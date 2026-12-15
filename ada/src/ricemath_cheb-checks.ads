--  The input checks of src/error.rs (check_slice, check_len, check_min_len).

package Ricemath_Cheb.Checks
  with SPARK_Mode => Off
is
   --  Bounded strings do not use SPARK.

   --  Empty_Slice if Len = 0, Too_Large if Len > Max_Len, else Ok.
   function Check_Slice (Label : String; Len : Size_Type) return Error;

   --  Length_Mismatch unless Found = Expected.
   function Check_Len
     (Label : String; Found, Expected : Size_Type) return Error;

   --  Slice_Too_Short unless Found >= Needed.
   function Check_Min_Len
     (Label : String; Found, Needed : Size_Type) return Error;
end Ricemath_Cheb.Checks;
