defmodule ExCubeclMediaEdgeTest do
  use ExUnit.Case, async: true

  test "media open/streams/close stub lifecycle" do
    assert {:ok, src} = ExCubecl.Media.open("dummy.mp4")
    assert {:ok, streams} = ExCubecl.Media.streams(src)
    assert is_list(streams)
    assert :ok = ExCubecl.Media.close(src)
  end

  test "transcode start/finish stub lifecycle" do
    assert {:ok, enc} = ExCubecl.Transcode.start("out.mp4", video: [codec: :h264])
    assert is_reference(enc)
    assert :ok = ExCubecl.Transcode.finish(enc)
  end

  test "filter invalid filter returns error" do
    {:ok, buf} = ExCubecl.buffer([0.0, 0.0, 0.0, 0.0], [4], :f32)
    frame = %ExCubecl.VideoFrame{handle: buf, width: 2, height: 2, format: :rgb24, pts: 0, duration: 1}
    assert {:error, {:unknown_filter, :nope}} = ExCubecl.Filter.apply(frame, :nope)
  end
end
