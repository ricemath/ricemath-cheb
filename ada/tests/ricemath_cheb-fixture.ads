with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;

--  Test code: the reader of the .tsv files of tests/fixtures/
--  (tests/common/mod.rs, go/internal/fixture/fixture.go).

package Ricemath_Cheb.Fixture
  with SPARK_Mode => Off
is
   --  Test code does not use SPARK.

   use Ada.Strings.Unbounded;

   package Field_Vectors is new Ada.Containers.Vectors
     (Index_Type => Positive, Element_Type => Unbounded_String);

   package Row_Vectors is new Ada.Containers.Vectors
     (Index_Type => Positive, Element_Type => Field_Vectors.Vector,
      "=" => Field_Vectors."=");

   --  The column names and the unparsed fields of each row.
   type Table is record
      Columns : Field_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
   end record;

   --  Splits the text of a table. Comment lines (first character #) are
   --  skipped, a final CR is removed. A bad row gives False and a Message
   --  that names the line, as "<Name>:<line>: got N fields, want M".
   function Parse
     (Text : String; Name : String; Result : out Table; Message : out Unbounded_String)
      return Boolean;

   --  Reads tests/fixtures/<Base>.tsv (Long_Float) or <Base>_f32.tsv (Float)
   --  from Dir. A missing file gives False and a Message.
   function Read
     (Path : String; Result : out Table; Message : out Unbounded_String) return Boolean;

   --  The index of a column, or 0 when it is absent.
   function Col (T : Table; Column : String) return Natural;

   --  A number field: inf, -inf, nan and decimal text. Ok is False for bad text.
   procedure Number (Field : String; Value : out Long_Float; Ok : out Boolean);

   --  The dash field "-" is an absent value or an empty list.
   function Is_Absent (Field : String) return Boolean
   is (Field = "-");
end Ricemath_Cheb.Fixture;
