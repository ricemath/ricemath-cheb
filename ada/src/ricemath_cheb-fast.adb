with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Cheb.Checks; use Ricemath_Cheb.Checks;

package body Ricemath_Cheb.Fast
  with SPARK_Mode => Off
is
   --  Float arithmetic does not use SPARK.
   package F64 is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);

   Pi   : constant Long_Float := 3.141592653589793;
   Half : constant Real := 0.5;

   type Word is mod 2**32;

   --  A complex number; the work space keeps it as two reals.
   type Cx is record
      Re : Real;
      Im : Real;
   end record;

   function Cis (Angle : Long_Float) return Cx
   is (Re => Real (F64.Cos (Angle)), Im => Real (F64.Sin (Angle)));

   function Mul (A, B : Cx) return Cx
   is (Re => A.Re * B.Re - A.Im * B.Im, Im => A.Re * B.Im + A.Im * B.Re);

   function Get (W : Vector; Pos : Natural) return Cx
   is (Re => W (Pos), Im => W (Pos + 1));

   procedure Put (W : in out Vector; Pos : Natural; V : Cx);

   procedure Put (W : in out Vector; Pos : Natural; V : Cx) is
   begin
      W (Pos) := V.Re;
      W (Pos + 1) := V.Im;
   end Put;

   function Pow2_Ceil (X : Natural) return Natural;
   function Check_Fast_Len (N : Size_Type) return Error;
   procedure Radix (W : in out Vector; Base, N : Natural; Inverse : Boolean);
   function Chirp (J, N : Natural) return Cx;
   procedure Fft (W : in out Vector; S, N, Scr : Natural);
   function Phase (First : Boolean; K, L : Natural) return Cx;
   function Check_Fast
     (Input : Vector; Out_Len : Natural; Work_Len : Natural; Forward : Boolean)
      return Error;
   procedure Transform
     (Input   : Vector;
      Output  : in out Vector;
      Work    : in out Vector;
      First   : Boolean;
      Forward : Boolean;
      Result  : out Error);

   --  The least power of two that is at least X.
   function Pow2_Ceil (X : Natural) return Natural is
      P : Natural := 1;
   begin
      while P < X loop
         P := P * 2;
      end loop;
      return P;
   end Pow2_Ceil;

   --  Input check of Rust fast_len.
   function Check_Fast_Len (N : Size_Type) return Error is
   begin
      if N = 0 then
         return (Kind => Empty_Slice, Empty_Name => Name ("input"));
      elsif N > Fast_Max_Len then
         return
           (Kind        => Too_Large,
            Large_Name  => Name ("input"),
            Large_Value => N,
            Large_Max   => Fast_Max_Len);
      end if;
      return (Kind => Ok);
   end Check_Fast_Len;

   procedure Work_Length
     (N : Size_Type; Length : out Size_Type; Result : out Error)
   is
      L : Size_Type;
      P : Size_Type := 1;
   begin
      Length := 0;
      Result := Check_Fast_Len (N);
      if Result.Kind /= Ok then
         return;
      end if;
      L := 2 * N;
      while P < 2 * L - 1 loop
         P := P * 2;
      end loop;
      Length := 2 * L + 4 * P;
   end Work_Length;

   --  The radix 2 FFT of N complex numbers that start at W (Base); N is a power of two.
   --  The inverse form divides by N.
   procedure Radix (W : in out Vector; Base, N : Natural; Inverse : Boolean) is
      J     : Word := 0;
      Bit   : Word;
      Len   : Natural := 2;
      Angle : Long_Float;
      Step  : Cx;
      Tw    : Cx;
      Blk   : Natural;
      Lo    : Natural;
      Hi    : Natural;
      A, B  : Cx;
      T     : Cx;
   begin
      for I in 1 .. N - 1 loop
         Bit := Word (N / 2);
         while (J and Bit) /= 0 loop
            J := J xor Bit;
            Bit := Bit / 2;
         end loop;
         J := J xor Bit;
         if I < Natural (J) then
            A := Get (W, Base + 2 * I);
            Put (W, Base + 2 * I, Get (W, Base + 2 * Natural (J)));
            Put (W, Base + 2 * Natural (J), A);
         end if;
      end loop;
      while Len <= N loop
         Angle := (if Inverse then 2.0 else -2.0) * Pi / Long_Float (Len);
         Step := Cis (Angle);
         Blk := 0;
         while Blk < N loop
            Tw := (Re => 1.0, Im => 0.0);
            for K in 0 .. Len / 2 - 1 loop
               if K mod 32 = 0 then
                  Tw := Cis (Angle * Long_Float (K));
               end if;
               Lo := Base + 2 * (Blk + K);
               Hi := Base + 2 * (Blk + K + Len / 2);
               A := Get (W, Lo);
               B := Get (W, Hi);
               T :=
                 (Re => B.Re * Tw.Re - B.Im * Tw.Im,
                  Im => B.Re * Tw.Im + B.Im * Tw.Re);
               Put (W, Hi, (Re => A.Re - T.Re, Im => A.Im - T.Im));
               Put (W, Lo, (Re => A.Re + T.Re, Im => A.Im + T.Im));
               Tw := Mul (Tw, Step);
            end loop;
            Blk := Blk + Len;
         end loop;
         Len := Len * 2;
      end loop;
      if Inverse then
         for K in Base .. Base + 2 * N - 1 loop
            W (K) := W (K) / Real (N);
         end loop;
      end if;
   end Radix;

   --  exp (-i pi j^2 / n), with j^2 reduced modulo 2 n.
   function Chirp (J, N : Natural) return Cx
   is (Cis
         (-Pi
          * Long_Float ((Size_Type (J) * Size_Type (J)) mod Size_Type (2 * N))
          / Long_Float (N)));

   --  The DFT of N complex numbers at W (S) by Bluestein's method when N is not a power
   --  of two; the scratch space starts at W (Scr).
   procedure Fft (W : in out Vector; S, N, Scr : Natural) is
      M : constant Natural := Pow2_Ceil (2 * N - 1);
      A : constant Natural := Scr;
      B : constant Natural := Scr + 2 * M;
      C : Cx;
   begin
      if Pow2_Ceil (N) = N then
         Radix (W, S, N, False);
         return;
      end if;
      for K in A .. A + 4 * M - 1 loop
         W (K) := 0.0;
      end loop;
      for J in 0 .. N - 1 loop
         C := Chirp (J, N);
         Put (W, A + 2 * J, Mul (Get (W, S + 2 * J), C));
         Put (W, B + 2 * J, (Re => C.Re, Im => -C.Im));
         if J > 0 then
            Put (W, B + 2 * (M - J), (Re => C.Re, Im => -C.Im));
         end if;
      end loop;
      Radix (W, A, M, False);
      Radix (W, B, M, False);
      for J in 0 .. M - 1 loop
         Put (W, A + 2 * J, Mul (Get (W, A + 2 * J), Get (W, B + 2 * J)));
      end loop;
      Radix (W, A, M, True);
      for J in 0 .. N - 1 loop
         Put (W, S + 2 * J, Mul (Get (W, A + 2 * J), Chirp (J, N)));
      end loop;
   end Fft;

   function Phase (First : Boolean; K, L : Natural) return Cx
   is (if First
       then Cis (-Pi * Long_Float (K) / Long_Float (L))
       else (Re => 1.0, Im => 0.0));

   --  The checks of Rust fast_check, in its order.
   function Check_Fast
     (Input : Vector; Out_Len : Natural; Work_Len : Natural; Forward : Boolean)
      return Error
   is
      Iname  : constant String := (if Forward then "values" else "coeffs");
      Oname  : constant String := (if Forward then "coeffs" else "values");
      E      : Error := Check_Fast_Len (Size_Type (Input'Length));
      Needed : Size_Type;
   begin
      if E.Kind /= Ok then
         return E;
      end if;
      for X of Input loop
         if not (abs X <= Real'Last) then
            return
              (Kind         => Invalid_Input,
               Input_Name   => Name (Iname),
               Input_Reason => Name ("every value must be finite"));
         end if;
      end loop;
      E := Check_Len (Oname, Size_Type (Out_Len), Size_Type (Input'Length));
      if E.Kind /= Ok then
         return E;
      end if;
      Work_Length (Size_Type (Input'Length), Needed, E);
      return Check_Min_Len ("work", Size_Type (Work_Len), Needed);
   end Check_Fast;

   procedure Transform
     (Input   : Vector;
      Output  : in out Vector;
      Work    : in out Vector;
      First   : Boolean;
      Forward : Boolean;
      Result  : out Error)
   is
      N        : constant Natural := Input'Length;
      L        : constant Natural :=
        (if N = 0 then 0 elsif First then 2 * N else 2 * (N - 1));
      S        : constant Natural := Work'First;
      Ph       : Cx;
      X        : Real;
      Cv       : Cx;
      V        : Real;
      Endpoint : Boolean;
      Mirror   : Natural;
      procedure Fill_Forward;

      procedure Fill_Forward is
      begin
         for J in 0 .. N - 1 loop
            X := Input (Input'First + J);
            Put (Work, S + 2 * J, (Re => X, Im => 0.0));
            Mirror := (if First then L - 1 - J else L - J);
            if Mirror < L then
               Put (Work, S + 2 * Mirror, (Re => X, Im => 0.0));
            end if;
         end loop;
      end Fill_Forward;

      procedure Fill_Inverse;

      procedure Fill_Inverse is
      begin
         for K in 0 .. N - 1 loop
            X := Input (Input'First + K);
            if K mod 2 = 1 then
               X := -X;
            end if;
            Endpoint := K = 0 or else (not First and then K = N - 1);
            if not Endpoint then
               X := X * Half;
            end if;
            Ph := Phase (First, K, L);
            Cv := (Re => X * Ph.Re, Im => X * Ph.Im);
            Put (Work, S + 2 * K, Cv);
            if K > 0 and then not Endpoint then
               Put (Work, S + 2 * (L - K), (Re => Cv.Re, Im => -Cv.Im));
            end if;
         end loop;
      end Fill_Inverse;

      procedure Extract;

      procedure Extract is
      begin
         for K in 0 .. N - 1 loop
            Cv := Get (Work, S + 2 * K);
            if Forward then
               V :=
                 Mul (Cv, Phase (First, K, L)).Re
                 / Real (if First then N else N - 1);
               if K = 0 or else (not First and then K = N - 1) then
                  V := V * Half;
               end if;
               Output (Output'First + K) := (if K mod 2 = 1 then -V else V);
            else
               Output (Output'First + K) := Cv.Re;
            end if;
         end loop;
      end Extract;

   begin
      Result := Check_Fast (Input, Output'Length, Work'Length, Forward);
      if Result.Kind /= Ok then
         return;
      elsif N = 1 then
         Output (Output'First) := Input (Input'First);
         return;
      end if;
      for K in S .. S + 2 * L - 1 loop
         Work (K) := 0.0;
      end loop;
      if Forward then
         Fill_Forward;
      else
         Fill_Inverse;
      end if;
      Fft (Work, S, L, S + 2 * L);
      Extract;
   end Transform;

   procedure Values_To_Coeffs_Fast
     (Values : Vector;
      Coeffs : in out Vector;
      Work   : in out Vector;
      Result : out Error) is
   begin
      Transform (Values, Coeffs, Work, False, True, Result);
   end Values_To_Coeffs_Fast;

   procedure Values_First_To_Coeffs_Fast
     (Values : Vector;
      Coeffs : in out Vector;
      Work   : in out Vector;
      Result : out Error) is
   begin
      Transform (Values, Coeffs, Work, True, True, Result);
   end Values_First_To_Coeffs_Fast;

   procedure Coeffs_To_Values_Fast
     (Coeffs : Vector;
      Values : in out Vector;
      Work   : in out Vector;
      Result : out Error) is
   begin
      Transform (Coeffs, Values, Work, False, False, Result);
   end Coeffs_To_Values_Fast;

   procedure Coeffs_To_Values_First_Fast
     (Coeffs : Vector;
      Values : in out Vector;
      Work   : in out Vector;
      Result : out Error) is
   begin
      Transform (Coeffs, Values, Work, True, False, Result);
   end Coeffs_To_Values_First_Fast;
end Ricemath_Cheb.Fast;
