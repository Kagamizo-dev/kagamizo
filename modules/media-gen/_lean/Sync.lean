/-
The mux contract (modules/media-gen, `mux`): ffmpeg's `-shortest` ends the
output when the shorter input ends, so a muxed clip is exactly as long as the
shorter of its two streams. The Rust `mux` is only correct if the device obeys
this, and `checks.media-gen` measures the file it produced to see that it does.

Every length is a whole number of milliseconds, the unit ../media shares with
its catalog and cut lists, so the three statements here and the measured file
speak the same numbers.
-/
namespace Kagamizo.MediaGen

/-- A clip length, in whole milliseconds. -/
abbrev Ms := Nat

/-- The length `-shortest` produces from a video and an audio stream. -/
def muxed (video audio : Ms) : Ms := min video audio

/-- The result never outruns its video: `-shortest` cannot lengthen a stream. -/
theorem muxed_le_video (v a : Ms) : muxed v a ≤ v := Nat.min_le_left v a

/-- Nor its audio. -/
theorem muxed_le_audio (v a : Ms) : muxed v a ≤ a := Nat.min_le_right v a

/-- When the video is the shorter stream, the result is the video's length. -/
theorem muxed_eq_video (v a : Ms) (h : v ≤ a) : muxed v a = v := Nat.min_eq_left h

/-- The order of the two inputs does not change the result, which is why the
    muxer may write either stream first. -/
theorem muxed_comm (v a : Ms) : muxed v a = muxed a v := Nat.min_comm v a

end Kagamizo.MediaGen
