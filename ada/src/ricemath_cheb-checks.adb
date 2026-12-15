package body Ricemath_Cheb.Checks
  with SPARK_Mode => Off
is
   function Check_Slice (Label : String; Len : Size_Type) return Error is
   begin
      if Len = 0 then
         return (Kind => Empty_Slice, Empty_Name => Name (Label));
      elsif Len > Max_Len then
         return
           (Kind        => Too_Large,
            Large_Name  => Name (Label),
            Large_Value => Len,
            Large_Max   => Max_Len);
      end if;
      return (Kind => Ok);
   end Check_Slice;

   function Check_Len
     (Label : String; Found, Expected : Size_Type) return Error is
   begin
      if Found = Expected then
         return (Kind => Ok);
      end if;
      return
        (Kind          => Length_Mismatch,
         Mismatch_Name => Name (Label),
         Expected      => Expected,
         Found         => Found);
   end Check_Len;

   function Check_Min_Len
     (Label : String; Found, Needed : Size_Type) return Error is
   begin
      if Found >= Needed then
         return (Kind => Ok);
      end if;
      return
        (Kind        => Slice_Too_Short,
         Short_Name  => Name (Label),
         Needed      => Needed,
         Short_Found => Found);
   end Check_Min_Len;
end Ricemath_Cheb.Checks;
