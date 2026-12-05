//! Every read-only query a real TS16 (Captivate 8.10, RH16) was asked in a census, with the
//! return code it gave. The census ran with the target set to reflectorless (EDM mode 5) and no
//! measurement taken. The simulator must give the same return code for each.

use ts16_sim::frame::{parse_line, Line};
use ts16_sim::instrument::{Config, Instrument};
use ts16_sim::scene::Scene;

/// (RPC, parameters, return code the TS16 gave).
const TS16_CENSUS: &[(u32, &str, u32)] = &[
    (0, "", 0),           // COM_NullProc
    (5034, "", 0),        // CSV_GetSWVersion
    (5003, "", 0),        // CSV_GetInstrumentNo
    (5004, "", 0),        // CSV_GetInstrumentName
    (5035, "", 0),        // CSV_GetDeviceConfig
    (5139, "25", 0),      // CSV_CheckProperty
    (5139, "44", 0),      // CSV_CheckProperty
    (110, "", 0),         // COM_GetSWVersion
    (5006, "", 0),        // CSV_GetUserInstrumentName
    (5100, "", 0),        // CSV_GetReflectorlessClass
    (108, "", 0),         // COM_GetDoublePrecision
    (113, "", 0),         // COM_GetBinaryAvailable
    (8011, "", 3081),     // WIR_GetRecFormat
    (5039, "", 0),        // CSV_CheckPower
    (5009, "", 3081),     // CSV_GetVBat
    (5010, "", 3081),     // CSV_GetVMem
    (5162, "", 0),        // CSV_GetCharging
    (5165, "", 0),        // CSV_GetVoltage
    (5011, "", 0),        // CSV_GetIntTemp
    (5008, "", 0),        // CSV_GetDateTime
    (5117, "", 0),        // CSV_GetDateTimeCentiSec
    (5156, "", 0),        // CSV_GetStartUpMessageMode
    (12003, "", 3081),    // CTL_GetUpCounter
    (14001, "", 0),       // SUP_GetConfig
    (23108, "", 0),       // KDM_GetLcdPower
    (2003, "1", 0),       // TMC_GetAngle1
    (2107, "1", 0),       // TMC_GetAngle5
    (2007, "", 0),        // TMC_GetInclineSwitch
    (2014, "", 0),        // TMC_GetAngSwitch
    (2026, "", 0),        // TMC_GetFace
    (2009, "", 0),        // TMC_GetStation
    (2011, "", 0),        // TMC_GetHeight
    (2021, "", 0),        // TMC_GetEdmMode
    (2022, "", 0),        // TMC_GetSignal
    (2023, "", 0),        // TMC_GetPrismCorr
    (2126, "", 0),        // TMC_GetSlopeDistCorr
    (2029, "", 0),        // TMC_GetAtmCorr
    (2031, "", 0),        // TMC_GetRefractiveCorr
    (2091, "", 0),        // TMC_GetRefractiveMethod
    (2151, "", 0),        // TMC_GetAtmPpm
    (2154, "", 0),        // TMC_GetGeoPpm
    (2108, "0,1", 1285),  // TMC_GetSimpleMea
    (2167, "0,1", 1285),  // TMC_GetFullMeas
    (2082, "0,1", 1285),  // TMC_GetCoordinate
    (2116, "0,1", 3),     // TMC_GetSimpleCoord
    (1070, "8", 0),       // EDM_IsContMeasActive
    (1040, "", 3081),     // EDM_GetTrkLightSwitch
    (1041, "", 3081),     // EDM_GetTrkLightBrightness
    (1044, "", 3081),     // EDM_GetBumerang
    (1058, "", 0),        // EDM_GetEglIntensity
    (5041, "", 0),        // CSV_GetLaserlotIntens
    (5042, "", 0),        // CSV_GetLaserlotStatus
    (17009, "", 3),       // BAP_GetPrismType
    (17031, "", 3),       // BAP_GetPrismType2
    (17022, "", 0),       // BAP_GetTargetType
    (17018, "", 0),       // BAP_GetMeasPrg
    (17023, "0", 0),      // BAP_GetPrismDef
    (17023, "1", 0),      // BAP_GetPrismDef
    (17034, "", 0),       // BAP_GetATRSetting
    (17036, "", 0),       // BAP_GetRedATRFov
    (17039, "", 27),      // BAP_GetATRPrecise
    (17003, "", 3081),    // BAP_GetLastDisplayedError
    (18006, "", 0),       // AUS_GetUserAtrState
    (18008, "", 0),       // AUS_GetUserLockState
    (6021, "", 0),        // MOT_ReadLockStatus
    (9008, "", 0),        // AUT_ReadTol
    (9012, "", 0),        // AUT_ReadTimeout
    (9019, "", 0),        // AUT_GetATRStatus
    (9021, "", 0),        // AUT_GetLockStatus
    (9030, "", 0),        // AUT_GetFineAdjustMode
    (9040, "", 0),        // AUT_GetUserSpiral
    (9042, "", 0),        // AUT_GetSearchArea
    (9102, "", 0),        // AUT_GetLockFlyMode
    (23627, "0", 3081),   // CAM_IsCameraReady
    (23627, "1", 3081),   // CAM_IsCameraReady
    (23636, "0", 3081),   // CAM_GetCameraPowerSwitch
    (23636, "1", 3081),   // CAM_GetCameraPowerSwitch
    (23609, "0", 3081),   // CAM_GetZoomFactor
    (23611, "0", 3081),   // CAM_GetCamPos
    (23619, "0,1", 3081), // CAM_GetCameraFoV
    (23668, "0", 3081),   // CAM_GetChipWindowSize
    (23624, "", 3081),    // CAM_OVC_GetActCameraCentre
    (23644, "", 27),      // CAM_AF_GetMotorPosition
    (23671, "", 3081),    // CAM_OAC_GetCrossHairPos
    (23400, "0", 27),     // IMG_GetTccConfig
    (23400, "2", 27),     // IMG_GetTccConfig
];

#[test]
fn return_codes_match_a_real_ts16_census() {
    let mut i = Instrument::new(Config::default(), Scene::default());
    for q in ["%R1Q,17021:1", "%R1Q,2020:5"] {
        let Line::Request(r) = parse_line(q.as_bytes()) else { panic!() };
        assert_eq!(i.handle(&r).reply.rc, 0, "{q}");
    }
    let mut wrong = Vec::new();
    for &(rpc, params, rc) in TS16_CENSUS {
        let line = format!("%R1Q,{rpc}:{params}");
        let Line::Request(r) = parse_line(line.as_bytes()) else { panic!("{line}") };
        let got = i.handle(&r).reply;
        if got.rc != rc || got.rc_com != 0 {
            wrong.push(format!("{line}: TS16 {rc}, simulator {}/{}", got.rc_com, got.rc));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {} differ:
{}",
        wrong.len(),
        TS16_CENSUS.len(),
        wrong.join(
            "
"
        )
    );
}
