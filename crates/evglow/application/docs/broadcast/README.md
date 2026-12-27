# The broadcast

`KeyboardBroadcast` opens the devices of the selection, opens the server and then follows three
things at once: the requests, the strokes of every device and the focused window. A device that ends
leaves the others running. Every connection to the compositor subscribes to the changes first and
then reads the focused window, so no change is lost between the two. Without a compositor the filter
is off, and the journal states it.
