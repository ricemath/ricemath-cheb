with Ada.Characters.Handling;
with Ada.Streams.Stream_IO;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Ricemath_Cheb.Fixture
  with SPARK_Mode => Off
is
   --  Test code does not use SPARK.

   function To_Real is new Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   Tab : constant Character := Character'Val (9);

   function Image (N : Natural) return String is
      S : constant String := Natural'Image (N);
   begin
      return S (S'First + 1 .. S'Last);
   end Image;

   --  Splits one line at the tabs.
   function Split (Line : String) return Field_Vectors.Vector is
      Result : Field_Vectors.Vector;
      Start  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = Tab then
            Result.Append (To_Unbounded_String (Line (Start .. I - 1)));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (To_Unbounded_String (Line (Start .. Line'Last)));
      return Result;
   end Split;

   function Parse
     (Text : String; Name : String; Result : out Table; Message : out Unbounded_String)
      return Boolean
   is
      Have_Header : Boolean := False;
      Line_No     : Natural := 0;
      Start       : Positive := Text'First;
      Last        : Integer := Text'Last;

      --  Handles the line Text (From .. To). False when the row is bad.
      function Line_Ok (From : Positive; To : Natural) return Boolean is
         Stop : Natural := To;
      begin
         if Stop >= From and then Text (Stop) = Character'Val (13) then
            Stop := Stop - 1;
         end if;
         if Stop >= From and then Text (From) = '#' then
            return True;
         end if;
         declare
            Fields : constant Field_Vectors.Vector := Split (Text (From .. Stop));
         begin
            if not Have_Header then
               if Stop < From then
                  Message := To_Unbounded_String (Name & ": empty header");
                  return False;
               end if;
               Result.Columns := Fields;
               Have_Header := True;
            elsif Fields.Length /= Result.Columns.Length then
               Message :=
                 To_Unbounded_String
                   (Name & ":" & Image (Line_No) & ": got " & Image (Natural (Fields.Length))
                    & " fields, want " & Image (Natural (Result.Columns.Length)));
               return False;
            else
               Result.Rows.Append (Fields);
            end if;
         end;
         return True;
      end Line_Ok;
   begin
      Result.Columns.Clear;
      Result.Rows.Clear;
      Message := Null_Unbounded_String;
      if Last >= Text'First and then Text (Last) = Character'Val (10) then
         Last := Last - 1;
      end if;
      if Last < Text'First then
         Message := To_Unbounded_String (Name & ": missing header");
         return False;
      end if;
      for I in Text'First .. Last + 1 loop
         if I = Last + 1 or else Text (I) = Character'Val (10) then
            Line_No := Line_No + 1;
            if not Line_Ok (Start, I - 1) then
               return False;
            end if;
            Start := I + 1;
         end if;
      end loop;
      if not Have_Header then
         Message := To_Unbounded_String (Name & ": missing header");
      end if;
      return Have_Header;
   end Parse;

   function Read
     (Path : String; Result : out Table; Message : out Unbounded_String) return Boolean
   is
      use Ada.Streams.Stream_IO;
      File : File_Type;
   begin
      Open (File, In_File, Path);
      declare
         Data : String (1 .. Natural (Size (File)));
      begin
         String'Read (Stream (File), Data);
         Close (File);
         return Parse (Data, Path, Result, Message);
      end;
   exception
      when Name_Error | Use_Error =>
         Message := To_Unbounded_String (Path & ": cannot open");
         return False;
   end Read;

   function Col (T : Table; Column : String) return Natural is
   begin
      for I in 1 .. Natural (T.Columns.Length) loop
         if To_String (T.Columns (I)) = Column then
            return I;
         end if;
      end loop;
      return 0;
   end Col;

   procedure Number (Field : String; Value : out Long_Float; Ok : out Boolean) is
      Lower : constant String := Ada.Characters.Handling.To_Lower (Field);
   begin
      Ok := True;
      if Lower in "nan" | "+nan" | "-nan" then
         Value := To_Real (16#7FF8_0000_0000_0000#);
      elsif Lower in "inf" | "+inf" | "infinity" | "+infinity" then
         Value := To_Real (16#7FF0_0000_0000_0000#);
      elsif Lower in "-inf" | "-infinity" then
         Value := To_Real (16#FFF0_0000_0000_0000#);
      else
         Value := Long_Float'Value (Field);
      end if;
   exception
      when Constraint_Error =>
         Value := 0.0;
         Ok := False;
   end Number;
end Ricemath_Cheb.Fixture;
