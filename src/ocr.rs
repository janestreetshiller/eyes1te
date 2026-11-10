use crate::model::OcrLine;
use anyhow::{Result, anyhow};
use objc2::AnyThread;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_foundation::{NSArray, NSDictionary, NSString, NSURL};
use objc2_vision::{
    VNImageOption, VNImageRequestHandler, VNRecognizeTextRequest, VNRequest,
    VNRequestTextRecognitionLevel,
};
use std::path::Path;

/// The Apple Vision text recognition depth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecognitionLevel {
    /// Highest fidelity. Used for terminal output and archival reads.
    Accurate,
    /// Fast pass. Used by the live dashboard overlay, where latency matters
    /// more than the last fraction of confidence.
    Fast,
}

/// Runs Apple's on-device Vision recognizer. No image or OCR text leaves the Mac.
pub fn recognize(path: &Path, level: RecognitionLevel) -> Result<Vec<OcrLine>> {
    let text_path = path
        .to_str()
        .ok_or_else(|| anyhow!("OCR path is not valid UTF-8: {}", path.display()))?;
    let ns_path = NSString::from_str(text_path);
    let url = NSURL::fileURLWithPath(&ns_path);
    let options = NSDictionary::<VNImageOption, AnyObject>::new();

    let request = VNRecognizeTextRequest::new();
    request.setRecognitionLevel(match level {
        RecognitionLevel::Accurate => VNRequestTextRecognitionLevel::Accurate,
        RecognitionLevel::Fast => VNRequestTextRecognitionLevel::Fast,
    });
    request.setUsesLanguageCorrection(true);
    request.setAutomaticallyDetectsLanguage(true);

    let request_ref: &VNRequest = &request;
    let requests = NSArray::from_slice(&[request_ref]);
    let handler = unsafe {
        VNImageRequestHandler::initWithURL_options(VNImageRequestHandler::alloc(), &url, &options)
    };
    handler
        .performRequests_error(&requests)
        .map_err(|error| anyhow!("Apple Vision OCR failed: {error:?}"))?;

    let observations = request.results().unwrap_or_default();
    let mut lines = Vec::with_capacity(observations.count());
    for index in 0..observations.count() {
        let observation = observations.objectAtIndex(index);
        let candidates = observation.topCandidates(1);
        if candidates.count() == 0 {
            continue;
        }
        let candidate: Retained<_> = candidates.objectAtIndex(0);
        let bounds = unsafe { observation.boundingBox() };
        lines.push(OcrLine {
            text: candidate.string().to_string(),
            confidence: candidate.confidence(),
            x: Some(bounds.origin.x),
            y: Some(bounds.origin.y),
            width: Some(bounds.size.width),
            height: Some(bounds.size.height),
        });
    }
    Ok(lines)
}

pub fn ensure_available() -> Result<()> {
    let request = VNRecognizeTextRequest::new();
    let languages = unsafe { request.supportedRecognitionLanguagesAndReturnError() }
        .map_err(|error| anyhow!("Apple Vision is unavailable: {error:?}"))?;
    if languages.count() == 0 {
        return Err(anyhow!("Apple Vision reports no OCR recognition languages"));
    }
    Ok(())
}
