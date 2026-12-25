use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{IMMDeviceEnumerator, MMDeviceEnumerator, eConsole, eRender};
use windows::Win32::System::Com::*;

pub fn set_volume(percent: usize) -> Result<(), String> {
    let work = std::thread::spawn(move || unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        let result = set_level(percent as f32 / 100.);
        CoUninitialize();
        result
    });
    let result = work.join().map_err(|_| "Could not change the volume".to_string())?;
    result.map_err(|error| format!("Could not change the volume: {}", error.message()))
}

unsafe fn set_level(level: f32) -> windows::core::Result<()> {
    unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let speaker = devices.GetDefaultAudioEndpoint(eRender, eConsole)?;
        let volume: IAudioEndpointVolume = speaker.Activate(CLSCTX_ALL, None)?;
        volume.SetMasterVolumeLevelScalar(level.clamp(0., 1.), std::ptr::null())?;
        volume.SetMute(level <= 0., std::ptr::null())
    }
}
