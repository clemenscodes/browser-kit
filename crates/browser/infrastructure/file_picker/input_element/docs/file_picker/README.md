# The file picker

`FilePicker::try_from(())` takes the document of the window. It clears the value of the input element before it
clicks it, so the choice of the same file fires `change` again. The browser opens the dialog only while it
handles an act of the person, such as a click.
