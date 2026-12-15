with Ada.Text_IO;
with Example_Text;

--  Prints the text of the checked example of docs/ada.md.
procedure Cheb_Example is
begin
   Ada.Text_IO.Put (Example_Text.Run);
end Cheb_Example;
