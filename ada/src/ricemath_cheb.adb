package body Ricemath_Cheb
  with SPARK_Mode => On
is
   function Image (V : Size_Type) return String is
      Text : constant String := Size_Type'Image (V);
   begin
      return Text (Text'First + 1 .. Text'Last);
   end Image;

   --  Bounded string conversion does not use SPARK.
   function Display (E : Error) return String
     with SPARK_Mode => Off
   is
   begin
      case E.Kind is
         when Ok              =>
            return "";

         when Invalid_Input   =>
            return
              "invalid input "
              & Names.To_String (E.Input_Name)
              & ": "
              & Names.To_String (E.Input_Reason);

         when Too_Large       =>
            return
              Names.To_String (E.Large_Name)
              & " = "
              & Image (E.Large_Value)
              & " is above the limit "
              & Image (E.Large_Max);

         when Length_Mismatch =>
            return
              "slice "
              & Names.To_String (E.Mismatch_Name)
              & " has length "
              & Image (E.Found)
              & ", it must have length "
              & Image (E.Expected);

         when Slice_Too_Short =>
            return
              "slice "
              & Names.To_String (E.Short_Name)
              & " has length "
              & Image (E.Short_Found)
              & ", it must have length "
              & Image (E.Needed)
              & " or more";

         when Empty_Slice     =>
            return "slice " & Names.To_String (E.Empty_Name) & " is empty";

         when No_Convergence  =>
            return "no convergence: " & Names.To_String (E.Conv_Reason);
      end case;
   end Display;
end Ricemath_Cheb;
