with Ada.Characters.Latin_1;
with Ada.Characters.Handling;
with Ada.Containers.Indefinite_Vectors;
with Ada.Strings.Unbounded;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Example_Text;

pragma Style_Checks ("-s-l");

package body Test_Docs is
   package Line_Vectors is new Ada.Containers.Indefinite_Vectors
     (Natural, String);
   use Line_Vectors;

   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;

   package Caller is new AUnit.Test_Caller (Fixture);

   type Text_Access is access constant String;

   Page : constant String := "docs/ada.md";

   Specs : constant array (1 .. 14) of Text_Access :=
     [new String'("ada/src/ricemath_cheb-fast.ads"),
      new String'("ada/src/ricemath_cheb-roots.ads"),
      new String'("ada/src/ricemath_cheb-construct.ads"),
      new String'("ada/src/ricemath_cheb-uncertainty.ads"),
      new String'("ada/src/ricemath_cheb.ads"),
      new String'("ada/src/ricemath_cheb-points.ads"),
      new String'("ada/src/ricemath_cheb-clenshaw.ads"),
      new String'("ada/src/ricemath_cheb-barycentric.ads"),
      new String'("ada/src/ricemath_cheb-calculus.ads"),
      new String'("ada/src/ricemath_cheb-algebra.ads"),
      new String'("ada/src/ricemath_cheb-eigen.ads"),
      new String'("ada/src/ricemath_cheb-transform.ads"),
      new String'("ada/src/ricemath_cheb-adaptive.ads"),
      new String'("ada/src/ricemath_cheb-remez.ads")];

   function Read_Lines (Path : String) return Line_Vectors.Vector;
   function Block (Lines : Line_Vectors.Vector; Marker : String)
     return Line_Vectors.Vector;
   function Split (Text : String) return Line_Vectors.Vector;
   procedure Same (Got, Want : Line_Vectors.Vector; Label : String);
   procedure Test_Example_Code (T : in out Fixture);
   procedure Test_Example_Output (T : in out Fixture);
   procedure Test_Every_Routine (T : in out Fixture);
   procedure Test_Section_Parts (T : in out Fixture);

   function Read_Lines (Path : String) return Line_Vectors.Vector is
      File   : Ada.Text_IO.File_Type;
      Result : Line_Vectors.Vector;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read_Lines;

   --  The lines of the fenced block that follows the marker line.
   function Block (Lines : Line_Vectors.Vector; Marker : String)
     return Line_Vectors.Vector
   is
      Result : Line_Vectors.Vector;
      I      : Natural := 0;
   begin
      while I <= Lines.Last_Index and then Lines (I) /= Marker loop
         I := I + 1;
      end loop;
      AUnit.Assertions.Assert (I <= Lines.Last_Index, "no marker " & Marker);
      I := I + 2;
      while I <= Lines.Last_Index and then Lines (I) /= "```" loop
         Result.Append (Lines (I));
         I := I + 1;
      end loop;
      return Result;
   end Block;

   function Split (Text : String) return Line_Vectors.Vector is
      Result : Line_Vectors.Vector;
      First  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = Ada.Characters.Latin_1.LF then
            Result.Append (Text (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      return Result;
   end Split;

   --  Fails with the number of the first line that differs.
   procedure Same (Got, Want : Line_Vectors.Vector; Label : String) is
      Count : constant Natural :=
        Natural'Max (Natural (Got.Length), Natural (Want.Length));
   begin
      for I in 0 .. Count - 1 loop
         AUnit.Assertions.Assert
           (I < Natural (Got.Length) and then I < Natural (Want.Length)
            and then Got.Element (I) = Want.Element (I),
            Label & ", line" & Natural'Image (I + 1) & " differs");
      end loop;
   end Same;

   procedure Test_Example_Code (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Same
        (Block (Read_Lines (Page), "<!-- example-code -->"),
         Read_Lines ("ada/examples/example_text.adb"),
         "docs/ada.md example code");
   end Test_Example_Code;

   procedure Test_Example_Output (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Same
        (Block (Read_Lines (Page), "<!-- example-output -->"),
         Split (Example_Text.Run),
         "docs/ada.md example output");
   end Test_Example_Output;

   --  Every procedure and function of the public specs has a name in the page.
   procedure Test_Every_Routine (T : in out Fixture) is
      pragma Unreferenced (T);
      Doc : constant Line_Vectors.Vector := Read_Lines (Page);
      Procedure_Key : aliased constant String := "   procedure ";
      Function_Key  : aliased constant String := "   function ";
      Keys : array (1 .. 2) of Text_Access;
   begin
      Keys (1) := Procedure_Key'Unchecked_Access;
      Keys (2) := Function_Key'Unchecked_Access;
      for Spec of Specs loop
         for Line of Read_Lines (Spec.all) loop
            for Key of Keys loop
               if Line'Length > Key.all'Length
                 and then Line (Line'First .. Line'First + Key.all'Length - 1) = Key.all
               then
                  declare
                     Rest : constant String :=
                       Line (Line'First + Key.all'Length .. Line'Last);
                     Stop : constant Natural :=
                       Ada.Strings.Fixed.Index (Rest, " ");
                     Name : constant String :=
                       (if Stop = 0 then Rest else Rest (Rest'First .. Stop - 1));
                     Found : Boolean := False;
                  begin
                     for D of Doc loop
                        if Ada.Strings.Fixed.Index (D, "`" & Name & "`") > 0 then
                           Found := True;
                           exit;
                        end if;
                     end loop;
                     AUnit.Assertions.Assert
                       (Found, Name & " (" & Spec.all & ") is not in docs/ada.md");
                  end;
               end if;
            end loop;
         end loop;
      end loop;
   end Test_Every_Routine;

   --  Each ### section has a call, units, errors and an example.
   procedure Test_Section_Parts (T : in out Fixture) is
      pragma Unreferenced (T);
      Doc   : constant Line_Vectors.Vector := Read_Lines (Page);
      Parts : constant array (1 .. 4) of Text_Access :=
        [new String'("**Call:**"), new String'("**Units:**"),
         new String'("**Errors:**"), new String'("**Example:**")];
      Seen  : array (Parts'Range) of Boolean := [others => False];
      Head  : String (1 .. 80) := [others => ' '];
      Last  : Natural := 0;
      Count : Natural := 0;

      procedure Close_Section;

      procedure Close_Section is
      begin
         if Last > 0 then
            for K in Parts'Range loop
               AUnit.Assertions.Assert
                 (Seen (K),
                  "section " & Head (1 .. Last) & " lacks " & Parts (K).all);
            end loop;
         end if;
      end Close_Section;
   begin
      for Line of Doc loop
         if Line'Length > 4 and then Line (Line'First .. Line'First + 3) = "### " then
            Close_Section;
            Count := Count + 1;
            Last := Natural'Min (Line'Length, Head'Length);
            Head (1 .. Last) := Line (Line'First .. Line'First + Last - 1);
            Seen := [others => False];
         elsif Line'Length > 3 and then Line (Line'First .. Line'First + 2) = "## " then
            Close_Section;
            Last := 0;
         end if;
         for K in Parts'Range loop
            if Ada.Strings.Fixed.Index (Line, Parts (K).all) > 0 then
               Seen (K) := True;
            end if;
         end loop;
      end loop;
      Close_Section;
      AUnit.Assertions.Assert (Count >= 17, "fewer than 17 function sections");
   end Test_Section_Parts;

   --  Only a form with a plain C declaration can use the language exception.
   function Deferred_Form (Name : String; Header : Line_Vectors.Vector) return Boolean is
      Last : Natural := Name'Last;
   begin
      if Name'Length > 6 and then Name (Last - 5 .. Last) = "_ratio" then
         Last := Last - 6;
      elsif Name'Length > 4 and then Name (Last - 3 .. Last) = "_i64" then
         Last := Last - 4;
      else
         return False;
      end if;
      for Line of Header loop
         if Ada.Strings.Fixed.Index (Line, " rm_cheb_" & Name (Name'First .. Last) & "(") > 0
         then
            return True;
         end if;
      end loop;
      return False;
   end Deferred_Form;

   --  Given deferred forms, coverage accepts only forms with a plain C function.
   procedure Test_Deferred_Forms (T : in out Fixture);

   procedure Test_Deferred_Forms (T : in out Fixture) is
      pragma Unreferenced (T);
      Header : Line_Vectors.Vector;
   begin
      Header.Append ("int32_t rm_cheb_eval_series(void);");
      for Suffix of Split
        ("ratio" & Ada.Characters.Latin_1.LF & "i64" & Ada.Characters.Latin_1.LF)
      loop
         AUnit.Assertions.Assert
           (Deferred_Form ("eval_series_" & Suffix, Header), "known form " & Suffix);
         AUnit.Assertions.Assert
           (not Deferred_Form ("orphan_" & Suffix, Header), "orphan form " & Suffix);
      end loop;
      AUnit.Assertions.Assert
        (not Deferred_Form ("eval_series", Header), "plain functions must be checked");
      AUnit.Assertions.Assert
        (not Deferred_Form ("eval_series_other", Header), "unknown forms must be checked");
      AUnit.Assertions.Assert
        (not Deferred_Form ("i64", Header), "short names must be checked");
   end Test_Deferred_Forms;

   --  Given the C header, when each function is looked up in the Ada specs, then
   --  each is there (as the same name in Ada case, or the name of the table) or has a
   --  reason. Given a header name that no spec has, the test fails and names it.
   procedure Test_Header_Coverage (T : in out Fixture);

   procedure Test_Header_Coverage (T : in out Fixture) is
      pragma Unreferenced (T);
      Key : constant String := "rm_cheb_";
      --  The C names that the Ada package gives under another name, or not at all.
      --  Ada = "" means that the Ada package has no routine; the reason follows.
      type Entry_Type is record
         C_Name : Text_Access;
         Ada    : Text_Access;
         Reason : Text_Access;
      end record;
      Table : constant array (1 .. 6) of Entry_Type :=
        [(new String'("fast_work_len"), new String'("work_length"),
          new String'("the Ada name is Work_Length in the package Fast")),
         (new String'("error_kind"), new String'(""),
          new String'("the Error record carries its Kind; it is a field in Ada")),
         (new String'("error_kind_name"), new String'(""),
          new String'("Display gives the text of the error; Kind is a field")),
         (new String'("status_name"), new String'(""),
          new String'("the type Status_Kind has the names as its literals")),
         (new String'("version"), new String'(""),
          new String'("the package has the constant Version")),
         (new String'("from_fn"), new String'(""),
          new String'("outside the row of the 17 functions; From_Fn_Adaptive "
                      & "takes the function as a generic formal and samples "
                      & "the same points"))];
      Header  : constant Line_Vectors.Vector := Read_Lines ("capi/include/ricemath_cheb.h");
      Missing : Ada.Strings.Unbounded.Unbounded_String;
      Count   : Natural := 0;

      function Lower (S : String) return String
      is (Ada.Characters.Handling.To_Lower (S));

      function In_Specs (Name : String) return Boolean is
      begin
         for Spec of Specs loop
            for Line of Read_Lines (Spec.all) loop
               for Kind in 1 .. 2 loop
                  declare
                     Word : constant String :=
                       (if Kind = 1 then "   procedure " else "   function ");
                  begin
                  if Line'Length > Word'Length
                    and then Line (Line'First .. Line'First + Word'Length - 1) = Word
                  then
                     declare
                        Rest : constant String :=
                          Line (Line'First + Word'Length .. Line'Last);
                        Stop : constant Natural := Ada.Strings.Fixed.Index (Rest, " ");
                     begin
                        if Lower (if Stop = 0 then Rest else Rest (Rest'First .. Stop - 1))
                          = Name
                        then
                           return True;
                        end if;
                     end;
                  end if;
                  end;
               end loop;
            end loop;
         end loop;
         return False;
      end In_Specs;
   begin
      for Line of Header loop
         declare
            Start : constant Natural := Ada.Strings.Fixed.Index (Line, Key);
            Stop  : constant Natural := Ada.Strings.Fixed.Index (Line, "(");
         begin
            if Start > 0 and then Stop > Start then
               declare
                  Name : constant String := Line (Start + Key'Length .. Stop - 1);
                  Done : Boolean := False;
               begin
                  if Name'Length > 4 and then Name (Name'Last - 3 .. Name'Last) = "_f32" then
                     Done := True;
                  end if;
                  for Gap of Read_Lines ("tools/language_gaps/ada.txt") loop
                     if Gap = Name then
                        Done := True;
                     end if;
                  end loop;
                  if Deferred_Form (Name, Header) then
                     Done := True;
                     declare
                        Documented : Boolean := False;
                        Suffix : constant String :=
                          (if Name (Name'Last - 3 .. Name'Last) = "_i64"
                           then "i64" else "ratio");
                     begin
                        for Row of Read_Lines ("docs/language-coverage.md") loop
                           if Row = "| ada | *_" & Suffix
                             & " | the forms of this language come with its own task |"
                           then
                              Documented := True;
                           end if;
                        end loop;
                        AUnit.Assertions.Assert (Documented, "no reason for " & Name);
                     end;
                  end if;
                  for E of Table loop
                     if E.C_Name.all = Name then
                        Done := True;
                        AUnit.Assertions.Assert (E.Reason'Length > 10, "reason of " & Name);
                        AUnit.Assertions.Assert
                          (E.Ada.all = "" or else In_Specs (E.Ada.all),
                           "the Ada name of " & Name & " is not in a spec");
                     end if;
                  end loop;
                  if not Done then
                     Count := Count + 1;
                     if not In_Specs (Name) then
                        Ada.Strings.Unbounded.Append (Missing, " " & Name);
                     end if;
                  end if;
               end;
            end if;
         end;
      end loop;
      AUnit.Assertions.Assert (Count > 30, "the header lists the functions");
      AUnit.Assertions.Assert
        (Ada.Strings.Unbounded.Length (Missing) = 0,
         "not in the Ada folder:" & Ada.Strings.Unbounded.To_String (Missing));
   end Test_Header_Coverage;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test
        (Caller.Create ("Deferred forms require a plain C function",
                        Test_Deferred_Forms'Access));
      Result.Add_Test
        (Caller.Create ("Every C header function is in Ada or has a reason",
                        Test_Header_Coverage'Access));
      Result.Add_Test
        (Caller.Create ("Page example code equals the file", Test_Example_Code'Access));
      Result.Add_Test
        (Caller.Create ("Page example output equals the run", Test_Example_Output'Access));
      Result.Add_Test
        (Caller.Create ("Every public routine is in the page", Test_Every_Routine'Access));
      Result.Add_Test
        (Caller.Create ("Each section has its parts", Test_Section_Parts'Access));
      return Result;
   end Suite;
end Test_Docs;
