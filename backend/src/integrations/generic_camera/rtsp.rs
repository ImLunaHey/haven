use crate::config::GenericCameraTargetConfig;
use anyhow::{Context, Result, ensure};
use bytes::Bytes;
use futures::Stream;
use std::{
    io,
    pin::Pin,
    process::Stdio,
    task::{Context as TaskContext, Poll},
    time::Duration,
};
use tokio::{
    process::{Child, ChildStdout, Command},
    time::timeout,
};
use tokio_util::io::ReaderStream;

const MAX_SNAPSHOT_BYTES: usize = 16 * 1024 * 1024;

pub async fn request_rtsp_snapshot(
    ffmpeg_path: &str,
    target: &GenericCameraTargetConfig,
) -> Result<Bytes> {
    ensure!(!target.rtsp_url.is_empty(), "camera has no RTSP URL");
    let output = timeout(
        Duration::from_secs(15),
        Command::new(ffmpeg_path)
            .args(snapshot_args(target))
            .kill_on_drop(true)
            .output(),
    )
    .await
    .context("RTSP snapshot timed out")?
    .context("could not start FFmpeg for RTSP snapshot")?;
    ensure!(
        output.status.success(),
        "FFmpeg could not read RTSP camera (exit status {})",
        output.status
    );
    ensure!(
        !output.stdout.is_empty() && output.stdout.len() <= MAX_SNAPSHOT_BYTES,
        "FFmpeg returned an invalid RTSP snapshot"
    );
    Ok(Bytes::from(output.stdout))
}

pub fn request_rtsp_stream(
    ffmpeg_path: &str,
    target: &GenericCameraTargetConfig,
) -> Result<FfmpegMjpegStream> {
    ensure!(!target.rtsp_url.is_empty(), "camera has no RTSP URL");
    let mut child = Command::new(ffmpeg_path)
        .args(stream_args(target))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .context("could not start FFmpeg for RTSP stream")?;
    let stdout = child
        .stdout
        .take()
        .context("FFmpeg stdout was unavailable")?;
    Ok(FfmpegMjpegStream {
        child,
        output: ReaderStream::new(stdout),
    })
}

pub struct FfmpegMjpegStream {
    child: Child,
    output: ReaderStream<ChildStdout>,
}

impl Stream for FfmpegMjpegStream {
    type Item = io::Result<Bytes>;

    fn poll_next(
        mut self: Pin<&mut Self>,
        context: &mut TaskContext<'_>,
    ) -> Poll<Option<Self::Item>> {
        Pin::new(&mut self.output).poll_next(context)
    }
}

impl Drop for FfmpegMjpegStream {
    fn drop(&mut self) {
        let _ = self.child.start_kill();
    }
}

fn common_args(target: &GenericCameraTargetConfig) -> Vec<String> {
    vec![
        "-hide_banner".into(),
        "-loglevel".into(),
        "error".into(),
        "-rtsp_transport".into(),
        "tcp".into(),
        "-i".into(),
        target.rtsp_url.clone(),
        "-an".into(),
    ]
}

fn snapshot_args(target: &GenericCameraTargetConfig) -> Vec<String> {
    let mut args = common_args(target);
    args.extend(
        [
            "-frames:v",
            "1",
            "-f",
            "image2pipe",
            "-vcodec",
            "mjpeg",
            "pipe:1",
        ]
        .map(str::to_owned),
    );
    args
}

fn stream_args(target: &GenericCameraTargetConfig) -> Vec<String> {
    let mut args = common_args(target);
    args.extend([
        "-vf".into(),
        format!(
            "scale={}:{}:force_original_aspect_ratio=decrease,pad={}:{}:(ow-iw)/2:(oh-ih)/2",
            target.width, target.height, target.width, target.height
        ),
        "-r".into(),
        target.fps.to_string(),
        "-q:v".into(),
        "5".into(),
        "-f".into(),
        "mpjpeg".into(),
        "-boundary_tag".into(),
        "frame".into(),
        "pipe:1".into(),
    ]);
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target() -> GenericCameraTargetConfig {
        GenericCameraTargetConfig {
            rtsp_url: "rtsp://camera.local/live".into(),
            width: 1920,
            height: 1080,
            fps: 12,
            ..GenericCameraTargetConfig::default()
        }
    }

    #[test]
    fn snapshot_process_is_bounded_to_one_jpeg_frame() {
        let args = snapshot_args(&target());
        assert!(args.windows(2).any(|pair| pair == ["-frames:v", "1"]));
        assert!(args.windows(2).any(|pair| pair == ["-f", "image2pipe"]));
        assert_eq!(args.last().map(String::as_str), Some("pipe:1"));
    }

    #[test]
    fn stream_process_uses_tcp_and_configured_dimensions_and_rate() {
        let args = stream_args(&target());
        assert!(
            args.windows(2)
                .any(|pair| pair == ["-rtsp_transport", "tcp"])
        );
        assert!(args.iter().any(|value| value.contains("scale=1920:1080")));
        assert!(args.windows(2).any(|pair| pair == ["-r", "12"]));
        assert!(args.windows(2).any(|pair| pair == ["-f", "mpjpeg"]));
    }

    #[tokio::test]
    async fn missing_ffmpeg_is_reported_without_panicking() {
        let error = request_rtsp_snapshot("haven-missing-ffmpeg", &target())
            .await
            .expect_err("missing executable");
        assert!(error.to_string().contains("could not start FFmpeg"));
    }
}
