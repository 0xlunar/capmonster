use crate::{CapMonster, CapMonsterError, Task};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::time::Duration;

/* IMPLEMENTED SOLVERS
- Recaptcha
    V2
    V3
    V2 Enterprise
    V3 Enterprise
    Click
- GeeTest
- Cloudflare
    Turnstile
    Challenge
    Waiting Room
- Datadome
- Basilisk
- TenDI
- Amazon AWS WAF
    Captcha
    Captcha and Challenge
    Challenge
- Binance
- Imperva (Incapsula)
- Prosopo
- Yidun
- MTCaptcha
- Altcha
- FunCaptcha
- TSPD
- FriendlyCaptcha
- Complex Image
    Audio
        Bills_audio
    Coordinate
        Shein
    Grid
        Bls
    Rotation
        Baidu
        Betpunch_3x3_rotate
        oocl_rotate_double_new
        oocl_rotate_new
    Text
        Dli_ensemble
        Mathsum
        portugal_text_find_icon
- ImageToText
    All Variants
- Hunt Captcha
- Alibaba Captcha
*/

macro_rules! impl_solver {
    ($solver:ty, $input:ty, $output:ty) => {
        impl CapMonster<$solver> {
            pub async fn create_task(
                &self,
                task: $input,
            ) -> Result<Task<$solver>, CapMonsterError> {
                self.create_task_internal(task).await
            }
        }

        impl Task<$solver> {
            pub async fn get_task_result(&self) -> Result<Option<$output>, CapMonsterError> {
                self.get_task_result_internal().await
            }
            pub async fn wait_for_result(
                &self,
                poll_rate: Option<Duration>,
                max_attempts: Option<usize>,
            ) -> Result<$output, CapMonsterError> {
                self.wait_for_result_internal(poll_rate, max_attempts).await
            }
        }
    };
}

macro_rules! set_key_option {
    ($key:ident, $value:ty) => {
        pub fn $key(mut self, $key: $value) -> Self {
            self.$key = Some($key);
            self
        }
    };
}

macro_rules! impl_task {
    ($lifetime:lifetime, $task:ident, $task_type:literal, {$($additional_static:ident: $additional_value:literal),*$(,)*}, {$($required_key:ident: $required_type:ty),*$(,)*}, {$($optional_key:ident: $optional_type:ty),*$(,)*}) => {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        pub struct $task<$lifetime> {
            #[serde(rename = "type")]
            _type: &'static str,
            $($additional_static: &'static str,)*
            $($required_key: $required_type,)*
            $($optional_key: Option<$optional_type>,)*
        }

        impl<$lifetime> $task<$lifetime> {
            pub fn new($($required_key: $required_type),*) -> Self {
                Self {
                    _type: $task_type,
                    $($additional_static: $additional_value,)*
                    $($required_key,)*
                    $($optional_key: None,)*
                }
            }

            $(set_key_option!($optional_key, $optional_type);)*
        }
    };
}

//////////////////////////////////////////////

pub struct CloudflareTurnstile;
impl_task!(
    'a,
    CloudflareTurnstileTask,
    "TurnstileTask",
    {},
    {
        website_url: &'a str,
        website_key: &'a str,
    },
    {
        user_agent: &'a str,
        page_action: &'a str,
        data: &'a str,
        proxy_type: &'a str,
        proxy_address: &'a str,
        proxy_port: &'a str,
        proxy_login: &'a str,
        proxy_password: &'a str
    }
);
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudflareTurnstileSolution {
    pub user_agent: String,
    pub token: String,
}

impl_solver!(
    CloudflareTurnstile,
    CloudflareTurnstileTask<'_>,
    CloudflareTurnstileSolution
);

//////////////////////////////////////////////

pub struct RecaptchaV2;
impl_task!(
    'a,
    RecaptchaV2Task,
    "RecaptchaV2Task",
    {},
    {
        website_url: &'a str,
        website_key: &'a str,
    },
    {
        recaptcha_data_s_value: &'a str,
        user_agent: &'a str,
        cookies: &'a str,
        is_invisible: bool,
        proxy_type: &'a str,
        proxy_address: &'a str,
        proxy_port: &'a str,
        proxy_login: &'a str,
        proxy_password: &'a str,
    }
);
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecaptchaV2Solution {
    pub g_recaptcha_response: String,
}

impl_solver!(RecaptchaV2, RecaptchaV2Task<'_>, RecaptchaV2Solution);

//////////////////////////////////////////////

pub struct RecaptchaV3;
impl_task!(
    'a,
    RecaptchaV3Task,
    "RecaptchaV3TaskProxyless",
    {},
    {
        website_url: &'a str,
        website_key: &'a str,
    },
    {
        is_enterprise: bool,
        min_score: f64,
        page_action: &'a str,
    }
);
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecaptchaV3Solution {
    g_recaptcha_response: String,
}

impl_solver!(RecaptchaV3, RecaptchaV3Task<'_>, RecaptchaV3Solution);

//////////////////////////////////////////////

pub struct RecaptchaV2Enterprise;
#[derive(Serialize)]
pub struct RecaptchaV2EnterpriseTaskPayload<'a> {
    s: &'a str,
}

impl<'a> RecaptchaV2EnterpriseTaskPayload<'a> {
    pub fn new(data: &'a str) -> Self {
        Self { s: data }
    }
}

impl_task!(
    'a,
    RecaptchaV2EnterpriseTask,
    "RecaptchaV2EnterpriseTask",
    {},
    {
        website_url: &'a str,
        website_key: &'a str,
    },
    {
        page_action: &'a str,
        enterprise_payload: RecaptchaV2EnterpriseTaskPayload<'a>,
        api_domain: &'a str,
        user_agent: &'a str,
        cookies: &'a str,
        proxy_type: &'a str,
        proxy_address: &'a str,
        proxy_port: &'a str,
        proxy_login: &'a str,
        proxy_password: &'a str,
    }
);
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecaptchaV2EnterpriseSolution {
    pub g_recaptcha_response: String,
}

impl_solver!(
    RecaptchaV2Enterprise,
    RecaptchaV2EnterpriseTask<'_>,
    RecaptchaV2EnterpriseSolution
);

//////////////////////////////////////////////

pub struct RecaptchaV3Enterprise;
impl_task!(
    'a,
    RecaptchaV3EnterpriseTask,
    "RecaptchaV3EnterpriseTask",
    {},
    {
        website_url: &'a str,
        website_key: &'a str,
    },
    {
        min_score: f64,
        page_action: &'a str,
    }
);
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecaptchaV3EnterpriseSolution {
    pub g_recaptcha_response: String,
}

impl_solver!(
    RecaptchaV3Enterprise,
    RecaptchaV3EnterpriseTask<'_>,
    RecaptchaV3EnterpriseSolution
);

//////////////////////////////////////////////

pub struct GeeTest;
impl_task!(
    'a,
    GeeTestTask,
    "GeeTestTask",
    {},
    {
        website_url: &'a str,
        gt: &'a str,
        challenge: &'a str,
        version: i64,
    },
    {
        geettest_api_server_subdomain: &'a str,
        geetest_get_lib: &'a str,
        user_agent: &'a str,
        proxy_type: &'a str,
        proxy_address: &'a str,
        proxy_port: &'a str,
        proxy_login: &'a str,
        proxy_password: &'a str,
    }
);
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeeTestSolution {
    pub challenge: String,
    pub validate: String,
    pub seccode: String,
}

impl_solver!(GeeTest, GeeTestTask<'_>, GeeTestSolution);

//////////////////////////////////////////////

pub struct CloudflareChallengeToken;
impl_task!(
    'a,
    CloudflareChallengeTokenTask,
    "TurnstileTask",
    {
        cloudflare_task_type: "token"
    },
    {
        website_url: &'a str,
        website_key: &'a str,
        page_action: &'a str,
        user_agent: &'a str,
        data: &'a str,
        page_data: &'a str,
    },
    {
        api_js_url: &'a str,
        proxy_type: &'a str,
        proxy_address: &'a str,
        proxy_port: &'a str,
        proxy_login: &'a str,
        proxy_password: &'a str
    }
);
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudflareChallengeTokenSolution {
    pub user_agent: String,
    pub token: String,
}

impl_solver!(
    CloudflareChallengeToken,
    CloudflareChallengeTokenTask<'_>,
    CloudflareChallengeTokenSolution
);

//////////////////////////////////////////////

pub struct CloudflareChallengeCookie;
impl_task!(
    'a,
    CloudflareChallengeCookieTask,
    "TurnstileTask",
    {
        cloudflare_task_type: "cf_clearance",
        website_key: "capmonster",
    },
    {
        website_url: &'a str,
        html_page_base64: &'a str,
        user_agent: &'a str,
        proxy_type: &'a str,
        proxy_address: &'a str,
        proxy_port: &'a str,
        proxy_login: &'a str,
        proxy_password: &'a str,
    },
    {}
);
#[derive(Deserialize)]
pub struct CloudflareChallengeCookieSolution {
    pub cf_clearance: String,
}

impl_solver!(
    CloudflareChallengeCookie,
    CloudflareChallengeCookieTask<'_>,
    CloudflareChallengeCookieSolution
);

//////////////////////////////////////////////

pub struct CloudflareWaitingRoom;
impl_task!(
    'a,
    CloudflareWaitingRoomTask,
    "TurnstileTask",
    {
        cloudflare_task_type: "wait_room"
    },
    {
        website_url: &'a str,
        website_key: &'a str,
        html_page_base64: &'a str,
        user_agent: &'a str,
        proxy_type: &'a str,
        proxy_address: &'a str,
        proxy_port: &'a str,
        proxy_login: &'a str,
        proxy_password: &'a str,
    },
    {}
);
#[derive(Deserialize)]
pub struct CloudflareWaitingRoomSolution {
    pub cf_clearance: String,
}

impl_solver!(
    CloudflareWaitingRoom,
    CloudflareWaitingRoomTask<'_>,
    CloudflareWaitingRoomSolution
);

//////////////////////////////////////////////

pub struct DataDome;
#[derive(Serialize)]
pub struct DataDomeTaskMetadata<'a> {
    captcha_url: &'a str,
    datadome_cookie: &'a str,
    datadome_version: Option<&'a str>,
}

impl<'a> DataDomeTaskMetadata<'a> {
    pub fn new(captcha_url: &'a str, datadome_cookie: &'a str) -> Self {
        Self {
            captcha_url,
            datadome_cookie,
            datadome_version: None,
        }
    }

    set_key_option!(datadome_version, &'a str);
}

impl_task!(
    'a,
    DataDomeTask,
    "CustomTask",
    {
        class: "DataDome"
    },
    {
        website_url: &'a str,
        metadata: DataDomeTaskMetadata<'a>,
        proxy_type: &'a str,
        proxy_address: &'a str,
        proxy_port: &'a str,
        proxy_login: &'a str,
        proxy_password: &'a str,
    },
    {
        user_agent: &'a str,
    }
);
#[derive(Deserialize)]
pub struct DataDomeSolution {
    pub domains: HashMap<String, DataDomeSolutionDomain>,
    pub url: Option<String>,
    pub fingerprint: Option<String>,
    pub headers: Option<String>,
    pub data: Option<Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataDomeSolutionDomain {
    pub cookies: DataDomeSolutionCookie,
    pub local_storage: Option<Value>,
}

#[derive(Deserialize)]
pub struct DataDomeSolutionCookie {
    pub datadome: String,
}

impl_solver!(DataDome, DataDomeTask<'_>, DataDomeSolution);

//////////////////////////////////////////////

pub struct Basilisk;
impl_task!(
    'a,
    BasiliskTask,
    "CustomTask",
    {
        class: "Basilisk"
    },
    {
        website_url: &'a str,
        website_key: &'a str,
    },
    {
        user_agent: &'a str,
        proxy_type: &'a str,
        proxy_address: &'a str,
        proxy_port: &'a str,
        proxy_login: &'a str,
        proxy_password: &'a str,
    }
);
#[derive(Deserialize)]
pub struct BasiliskSolution {
    pub data: BasiliskSolutionData,
    pub headers: BasiliskSolutionHeaders,
}
#[derive(Deserialize)]
pub struct BasiliskSolutionData {
    pub captcha_response: String,
}
#[derive(Deserialize)]
pub struct BasiliskSolutionHeaders {
    #[serde(rename = "User-Agent")]
    pub user_agent: String,
}

impl_solver!(Basilisk, BasiliskTask<'_>, BasiliskSolution);

//////////////////////////////////////////////

pub struct TenDI;
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TenDITaskMetadata<'a> {
    captcha_url: Option<&'a str>,
}

impl<'a> TenDITaskMetadata<'a> {
    pub fn new() -> Self {
        Self { captcha_url: None }
    }

    set_key_option!(captcha_url, &'a str);
}

impl_task!(
    'a,
    TenDITask,
    "CustomTask",
    {
        class: "TenDI"
    },
    {
        website_url: &'a str,
        website_key: &'a str,
    },
    {
        metadata: TenDITaskMetadata<'a>,
        user_agent: &'a str,
        proxy_type: &'a str,
        proxy_address: &'a str,
        proxy_port: &'a str,
        proxy_login: &'a str,
        proxy_password: &'a str,
    }
);
#[derive(Deserialize)]
pub struct TenDISolution {
    pub data: BasiliskSolutionData,
    pub headers: BasiliskSolutionHeaders,
}
#[derive(Deserialize)]
pub struct TenDISolutionData {
    pub randstr: String,
    pub ticket: String,
}
#[derive(Deserialize)]
pub struct TenDISolutionHeaders {
    #[serde(rename = "User-Agent")]
    pub user_agent: String,
}

impl_solver!(TenDI, TenDITask<'_>, TenDISolution);

//////////////////////////////////////////////

pub struct AmazonAWSWAF;
#[derive(Serialize)]
#[serde(untagged, rename_all = "camelCase")]
pub enum AmazonAWSWAFTaskData<'a> {
    #[serde(rename_all = "camelCase")]
    Captcha {
        website_key: &'a str,
        user_agent: &'a str,
        captcha_script: &'a str,
    },
    #[serde(rename_all = "camelCase")]
    CaptchaAndChallenge {
        website_key: &'a str,
        challenge_script: &'a str,
        captcha_script: &'a str,
        context: &'a str,
        iv: &'a str,
    },
    #[serde(rename_all = "camelCase")]
    Challenge {
        challenge_script: &'a str,
        context: &'a str,
        iv: &'a str,
    },
}

impl<'a> AmazonAWSWAFTaskData<'a> {
    pub fn captcha(website_key: &'a str, captcha_script: &'a str, user_agent: &'a str) -> Self {
        Self::Captcha {
            website_key,
            user_agent,
            captcha_script,
        }
    }

    pub fn captcha_and_challenge(
        website_key: &'a str,
        challenge_script: &'a str,
        captcha_script: &'a str,
        context: &'a str,
        iv: &'a str,
    ) -> Self {
        Self::CaptchaAndChallenge {
            website_key,
            challenge_script,
            captcha_script,
            context,
            iv,
        }
    }

    pub fn challenge(challenge_script: &'a str) -> Self {
        Self::Challenge {
            challenge_script,
            context: "",
            iv: "",
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AmazonAWSWAFTask<'a> {
    #[serde(rename = "type")]
    _type: &'static str,
    cookie_solution: bool,
    #[serde(rename = "websiteURL")]
    website_url: &'a str,
    #[serde(flatten)]
    task_data: AmazonAWSWAFTaskData<'a>,
    proxy_type: Option<&'a str>,
    proxy_address: Option<&'a str>,
    proxy_port: Option<&'a str>,
    proxy_login: Option<&'a str>,
    proxy_password: Option<&'a str>,
}

impl<'a> AmazonAWSWAFTask<'a> {
    pub fn new(website_url: &'a str, data: AmazonAWSWAFTaskData<'a>) -> Self {
        Self {
            _type: "AmazonTask",
            cookie_solution: true,
            website_url,
            task_data: data,
            proxy_type: None,
            proxy_address: None,
            proxy_port: None,
            proxy_login: None,
            proxy_password: None,
        }
    }

    set_key_option!(proxy_type, &'a str);
    set_key_option!(proxy_address, &'a str);
    set_key_option!(proxy_port, &'a str);
    set_key_option!(proxy_login, &'a str);
    set_key_option!(proxy_password, &'a str);
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AmazonAWSWAFSolution {
    pub cookies: AmazonAWSWAFSolutionCookies,
    pub user_agent: String,
}

#[derive(Deserialize)]
pub struct AmazonAWSWAFSolutionCookies {
    #[serde(rename = "aws-waf-token")]
    pub aws_waf_token: String,
}

impl_solver!(AmazonAWSWAF, AmazonAWSWAFTask<'_>, AmazonAWSWAFSolution);

//////////////////////////////////////////////

pub struct Binance;
impl_task!(
    'a,
    BinanceTask,
    "BinanceTask",
    {},
    {
        website_url: &'a str,
        website_key: &'a str,
        validate_id: &'a str,
    },
    {
        user_agent: &'a str,
        proxy_type: &'a str,
        proxy_address: &'a str,
        proxy_port: &'a str,
        proxy_login: &'a str,
        proxy_password: &'a str,
    }
);
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BinanceSolution {
    pub token: String,
    pub user_agent: String,
}

impl_solver!(Binance, BinanceTask<'_>, BinanceSolution);

//////////////////////////////////////////////

pub struct Imperva;
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImpervaTaskMetadata<'a> {
    incapsula_script_url: &'a str,
    incapsula_cookies: &'a str,
    reese84_url_endpoint: Option<&'a str>,
}

impl<'a> ImpervaTaskMetadata<'a> {
    pub fn new(script_url: &'a str, cookies: &'a str) -> Self {
        Self {
            incapsula_script_url: script_url,
            incapsula_cookies: cookies,
            reese84_url_endpoint: None,
        }
    }

    set_key_option!(reese84_url_endpoint, &'a str);
}

impl_task!(
    'a,
    ImpervaTask,
    "CustomTask",
    {
        class: "Imperva",
    },
    {
        website_url: &'a str,
        website_key: &'a str,
        metadata: ImpervaTaskMetadata<'a>,
        proxy_type: &'a str,
        proxy_address: &'a str,
        proxy_port: &'a str,
        proxy_login: &'a str,
        proxy_password: &'a str,
    },
    {
        user_agent: &'a str,
    }
);
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImpervaSolution {
    pub domains: HashMap<String, ImpervaSolutionDomain>,
    pub user_agent: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImpervaSolutionDomain {
    pub cookies: ImpervaSolutionCookie,
}

#[derive(Deserialize)]
pub struct ImpervaSolutionCookie {
    pub ___utmvc: String,
}

impl_solver!(Imperva, ImpervaTask<'_>, ImpervaSolution);

//////////////////////////////////////////////

pub struct Prosopo;
impl_task!(
    'a,
    ProsopoTask,
    "ProsopoTask",
    {},
    {
        website_url: &'a str,
        website_key: &'a str,
    },
    {
        user_agent: &'a str,
        proxy_type: &'a str,
        proxy_address: &'a str,
        proxy_port: &'a str,
        proxy_login: &'a str,
        proxy_password: &'a str,
    }
);
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProsopoSolution {
    pub token: String,
}

impl_solver!(Prosopo, ProsopoTask<'_>, ProsopoSolution);

//////////////////////////////////////////////

pub struct Yidun;
impl_task!(
    'a,
    YidunTask,
    "YidunTask",
    {},
    {
        website_url: &'a str,
        website_key: &'a str,
    },
    {
        user_agent: &'a str,
        yidun_get_lib: &'a str,
        yidun_api_server_subdomain: &'a str,
        challenge: &'a str,
        hcg: &'a str,
        hct: i64,
        proxy_type: &'a str,
        proxy_address: &'a str,
        proxy_port: &'a str,
        proxy_login: &'a str,
        proxy_password: &'a str,
    }
);
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct YidunSolution {
    pub token: String,
}

impl_solver!(Yidun, YidunTask<'_>, YidunSolution);

//////////////////////////////////////////////

pub struct MTCaptcha;
impl_task!(
    'a,
    MTCaptchaTask,
    "MTCaptchaTask",
    {},
    {
        website_url: &'a str,
        website_key: &'a str,
    },
    {
        user_agent: &'a str,
        page_action: &'a str,
        is_invisible: bool,
        proxy_type: &'a str,
        proxy_address: &'a str,
        proxy_port: &'a str,
        proxy_login: &'a str,
        proxy_password: &'a str,
    }
);
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MTCaptchaSolution {
    pub token: String,
}

impl_solver!(MTCaptcha, MTCaptchaTask<'_>, MTCaptchaSolution);

//////////////////////////////////////////////

pub struct Altcha;
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AltchaMetadata<'a> {
    challenge: &'a str,
    iterations: &'a str,
    salt: &'a str,
    signature: &'a str,
}

impl<'a> AltchaMetadata<'a> {
    pub fn new(challenge: &'a str, iterations: &'a str, salt: &'a str, signature: &'a str) -> Self {
        Self {
            challenge,
            iterations,
            salt,
            signature,
        }
    }
}

impl_task!(
    'a,
    AltchaTask,
    "CustomTask",
    {
        class: "altcha"
    },
    {
        website_url: &'a str,
        website_key: &'a str,
        metadata: AltchaMetadata<'a>,
    },
    {
        user_agent: &'a str,
        page_action: &'a str,
        is_invisible: bool,
        proxy_type: &'a str,
        proxy_address: &'a str,
        proxy_port: &'a str,
        proxy_login: &'a str,
        proxy_password: &'a str,
    }
);
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AltchaSolution {
    pub data: AltchaSolutionData,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AltchaSolutionData {
    pub token: String,
    pub number: i64,
}

impl_solver!(Altcha, AltchaTask<'_>, AltchaSolution);

//////////////////////////////////////////////

pub struct FunCaptcha;
impl_task!(
    'a,
    FunCaptchaTask,
    "FunCaptchaTask",
    {},
    {
        website_url: &'a str,
        website_public_key: &'a str,
        proxy_type: &'a str,
        proxy_address: &'a str,
        proxy_port: &'a str,
        proxy_login: &'a str,
        proxy_password: &'a str,
    },
    {
        data: &'a str,
        funcaptcha_api_j_s_subdomain: &'a str, // _j_s_ is due to camelCase serde renaming
        user_agent: &'a str,
        cookies: &'a str,
    }
);
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FunCaptchaSolution {
    pub token: String,
    pub user_agent: String,
}

impl_solver!(FunCaptcha, FunCaptchaTask<'_>, FunCaptchaSolution);

//////////////////////////////////////////////

pub struct TSPD;
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TSPDTaskMetadata<'a> {
    tspd_cookie: &'a str,
    html_page_base64: &'a str,
}

impl<'a> TSPDTaskMetadata<'a> {
    pub fn new(tspd_cookie: &'a str, html_page_base64: &'a str) -> Self {
        Self {
            tspd_cookie,
            html_page_base64,
        }
    }
}

impl_task!(
    'a,
    TSPDTask,
    "CustomTask",
    {
        class: "tpsd",
    },
    {
        website_url: &'a str,
        metadata: TSPDTaskMetadata<'a>,
        proxy_type: &'a str,
        proxy_address: &'a str,
        proxy_port: &'a str,
        proxy_login: &'a str,
        proxy_password: &'a str,
    },
    {
        user_agent: &'a str,
    }
);
#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct TSPDSolution {
    pub domains: HashMap<String, TSPDSolutionDomain>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct TSPDSolutionDomain {
    pub cookies: HashMap<String, String>,
}

impl_solver!(TSPD, TSPDTask<'_>, TSPDSolution);

//////////////////////////////////////////////

pub struct FriendlyCaptcha;
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FriendlyCaptchaTaskMetadata<'a> {
    api_get_lib: &'a str,
}

impl<'a> FriendlyCaptchaTaskMetadata<'a> {
    pub fn new(api_get_lib: &'a str) -> Self {
        Self { api_get_lib }
    }
}

impl_task!(
    'a,
    FriendlyCaptchaTask,
    "CustomTask",
    {
        class: "friendly",
    },
    {
        website_url: &'a str,
        website_key: &'a str,
        metadata: FriendlyCaptchaTaskMetadata<'a>,
    },
    {
        user_agent: &'a str,
        proxy_type: &'a str,
        proxy_address: &'a str,
        proxy_port: &'a str,
        proxy_login: &'a str,
        proxy_password: &'a str,
    }
);
#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct FriendlyCaptchaSolution {
    pub data: FriendlyCaptchaSolutionData,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct FriendlyCaptchaSolutionData {
    pub token: String,
}

impl_solver!(
    FriendlyCaptcha,
    FriendlyCaptchaTask<'_>,
    FriendlyCaptchaSolution
);

//////////////////////////////////////////////

pub struct RecaptchaClick;

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct RecaptchaClickMetadata<'a> {
    grid: RecaptchaClickGridSize,
    task_definition: Option<&'a str>,
    task: Option<&'a str>,
}

impl<'a> RecaptchaClickMetadata<'a> {
    pub fn new_with_task_definition(
        grid: RecaptchaClickGridSize,
        task_definition: &'a str,
    ) -> Self {
        Self {
            grid,
            task_definition: Some(task_definition),
            task: None,
        }
    }

    pub fn new_with_task(grid: RecaptchaClickGridSize, task: &'a str) -> Self {
        Self {
            grid,
            task_definition: None,
            task: Some(task),
        }
    }
}

#[derive(Serialize)]
pub enum RecaptchaClickGridSize {
    #[serde(rename = "1x1")]
    OneByOne,
    #[serde(rename = "3x3")]
    ThreeByThree,
    #[serde(rename = "4x4")]
    FourByFour,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecaptchaClickTask<'a> {
    #[serde(rename = "type")]
    _type: &'static str,
    class: &'static str,
    metadata: RecaptchaClickMetadata<'a>,
    image_urls: Option<&'a [&'a str]>,
    image_base64: Option<&'a [&'a str]>,
    user_agent: Option<&'a str>,
    website_url: Option<&'a str>,
}

impl<'a> RecaptchaClickTask<'a> {
    pub fn new_with_image_urls(
        metadata: RecaptchaClickMetadata<'a>,
        image_urls: &'a [&'a str],
    ) -> Self {
        Self {
            _type: "ComplexImageTask",
            class: "recaptcha",
            metadata,
            image_urls: Some(image_urls),
            image_base64: None,
            user_agent: None,
            website_url: None,
        }
    }

    pub fn new_with_image_base64(
        metadata: RecaptchaClickMetadata<'a>,
        image_base64: &'a [&'a str],
    ) -> Self {
        Self {
            _type: "ComplexImageTask",
            class: "recaptcha",
            metadata,
            image_urls: None,
            image_base64: Some(image_base64),
            user_agent: None,
            website_url: None,
        }
    }

    set_key_option!(user_agent, &'a str);
    set_key_option!(website_url, &'a str);
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecaptchaClickSolution {
    pub answer: Vec<bool>,
}

impl_solver!(
    RecaptchaClick,
    RecaptchaClickTask<'_>,
    RecaptchaClickSolution
);

//////////////////////////////////////////////

pub struct ComplexImage;

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct ComplexImageTaskMetadata<'a> {
    task: ComplexImageTaskName,
    task_argument: Option<&'a str>,
    payload_type: Option<&'a str>,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ComplexImageTaskName {
    BillsAudio,
    Shein,
    #[serde(rename = "bls_3x3")]
    Bls3x3,
    Baidu,
    #[serde(rename = "betpunch_3x3_rotate")]
    Betpunch3x3Rotate,
    OoclRotateDoubleNew,
    OoclRotateNew,
    #[serde(rename = "dli")]
    DliEnsemble,
    #[serde(rename = "MathSum")]
    Mathsum,
    PortugalTextFindIcon,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComplexImageTask<'a> {
    #[serde(rename = "type")]
    _type: &'a str,
    class: &'a str,
    images_base64: &'a [&'a str],
    metadata: ComplexImageTaskMetadata<'a>,
}

impl<'a> ComplexImageTask<'a> {
    pub fn new_bills_audio(audio_base64: &'a [&'a str]) -> Self {
        Self {
            _type: "ComplexImageTask",
            class: "recognition",
            images_base64: audio_base64,
            metadata: ComplexImageTaskMetadata {
                task: ComplexImageTaskName::BillsAudio,
                task_argument: None,
                payload_type: Some("Audio"),
            },
        }
    }
    pub fn new_shein(images_base64: &'a [&'a str]) -> Self {
        Self {
            _type: "ComplexImageTask",
            class: "recognition",
            images_base64,
            metadata: ComplexImageTaskMetadata {
                task: ComplexImageTaskName::Shein,
                task_argument: None,
                payload_type: None,
            },
        }
    }
    pub fn new_bls(images_base64: &'a [&'a str], task_argument: &'a str) -> Self {
        Self {
            _type: "ComplexImageTask",
            class: "recognition",
            images_base64,
            metadata: ComplexImageTaskMetadata {
                task: ComplexImageTaskName::Bls3x3,
                task_argument: Some(task_argument),
                payload_type: None,
            },
        }
    }
    pub fn new_baidu(images_base64: &'a [&'a str]) -> Self {
        Self {
            _type: "ComplexImageTask",
            class: "recognition",
            images_base64,
            metadata: ComplexImageTaskMetadata {
                task: ComplexImageTaskName::Baidu,
                task_argument: None,
                payload_type: None,
            },
        }
    }
    pub fn new_betpunch_3x3_rotate(images_base64: &'a [&'a str]) -> Self {
        Self {
            _type: "ComplexImageTask",
            class: "recognition",
            images_base64,
            metadata: ComplexImageTaskMetadata {
                task: ComplexImageTaskName::Betpunch3x3Rotate,
                task_argument: None,
                payload_type: None,
            },
        }
    }
    pub fn new_oocl_rotate_double_new(images_base64: &'a [&'a str]) -> Self {
        Self {
            _type: "ComplexImageTask",
            class: "recognition",
            images_base64,
            metadata: ComplexImageTaskMetadata {
                task: ComplexImageTaskName::OoclRotateDoubleNew,
                task_argument: None,
                payload_type: None,
            },
        }
    }
    pub fn new_oocl_rotate_new(images_base64: &'a [&'a str]) -> Self {
        Self {
            _type: "ComplexImageTask",
            class: "recognition",
            images_base64,
            metadata: ComplexImageTaskMetadata {
                task: ComplexImageTaskName::OoclRotateNew,
                task_argument: None,
                payload_type: None,
            },
        }
    }
    pub fn new_dli_ensemble(images_base64: &'a [&'a str]) -> Self {
        Self {
            _type: "ComplexImageTask",
            class: "recognition",
            images_base64,
            metadata: ComplexImageTaskMetadata {
                task: ComplexImageTaskName::DliEnsemble,
                task_argument: None,
                payload_type: None,
            },
        }
    }
    pub fn new_mathsum(images_base64: &'a [&'a str]) -> Self {
        Self {
            _type: "ComplexImageTask",
            class: "recognition",
            images_base64,
            metadata: ComplexImageTaskMetadata {
                task: ComplexImageTaskName::Mathsum,
                task_argument: None,
                payload_type: None,
            },
        }
    }
    pub fn new_portugal_text_find_icon(
        images_base64: &'a [&'a str],
        task_argument: &'a str,
    ) -> Self {
        Self {
            _type: "ComplexImageTask",
            class: "recognition",
            images_base64,
            metadata: ComplexImageTaskMetadata {
                task: ComplexImageTaskName::PortugalTextFindIcon,
                task_argument: Some(task_argument),
                payload_type: None,
            },
        }
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
pub enum ComplexImageSolution {
    Audio(ComplexImageSolutionAudio),
    Coordinate(ComplexImageSolutionCoordinate),
    Grid(ComplexImageSolutionGrid),
    Rotation(ComplexImageSolutionRotation),
    Text(ComplexImageSolutionText),
}

#[derive(Deserialize)]
pub struct ComplexImageSolutionMetadata {
    pub answer_type: String,
}

#[derive(Deserialize)]
pub struct ComplexImageSolutionAudio {
    pub answer: Vec<i64>,
    pub metadata: ComplexImageSolutionMetadata,
}

#[derive(Deserialize)]
pub struct ComplexImageCoordinate {
    #[serde(rename = "X")]
    pub x: f64,
    #[serde(rename = "Y")]
    pub y: f64,
}

#[derive(Deserialize)]
pub struct ComplexImageSolutionCoordinate {
    pub answer: Vec<ComplexImageCoordinate>,
    pub metadata: ComplexImageSolutionMetadata,
}

#[derive(Deserialize)]
pub struct ComplexImageSolutionGrid {
    pub answer: Vec<bool>,
    pub metadata: ComplexImageSolutionMetadata,
}

#[derive(Deserialize)]
pub struct ComplexImageSolutionRotation {
    pub answer: Vec<f64>,
    pub metadata: ComplexImageSolutionMetadata,
}

#[derive(Deserialize)]
pub struct ComplexImageSolutionText {
    pub answer: String,
    pub metadata: ComplexImageSolutionMetadata,
}

impl_solver!(ComplexImage, ComplexImageTask<'_>, ComplexImageSolution);

//////////////////////////////////////////////

pub struct ImageToText;

#[derive(Serialize)]
#[serde(rename = "lowercase")]
pub enum ImageToTextModule<'a> {
    Amazon,
    Apple,
    BotDetect,
    Facebook,
    Gmx,
    Google,
    Hotmail,
    MailRu,
    OkEng,
    OkRus,
    PartiallyBlur,
    RamblerRus,
    RamblerRusNew,
    SolveMedia,
    Steam,
    Vk,
    Whatsapp,
    #[serde(rename = "wikimedia_paddle_ensemble")]
    WikimediaPaddleEnsemble,
    Yandex,
    YandexNew,
    YandexWave,
    YandexWaveLatin,
    #[serde(rename = "captcha_math")]
    CaptchaMath,
    Sat,
    #[serde(rename = "bls_text")]
    BlsText,
    Universal,
    Other(&'a str),
}

#[derive(Serialize)]
#[serde(transparent)]
pub struct ImageToTextRecognisingThreshold(u8);

impl ImageToTextRecognisingThreshold {
    pub fn new(threshold: u8) -> Self {
        Self(threshold.min(100))
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageToTextTask<'a> {
    #[serde(rename = "task")]
    _type: &'static str,
    body: &'a str,
    cap_monster_module: ImageToTextModule<'a>,
    #[serde(rename = "recognizingThreshold")]
    recognising_threshold: Option<ImageToTextRecognisingThreshold>,
    case: Option<bool>,
    numeric: Option<u8>,
    math: Option<bool>,
}

impl<'a> ImageToTextTask<'a> {
    pub fn new(module: ImageToTextModule<'a>, image_base64: &'a str) -> Self {
        Self {
            _type: "ImageToTextTask",
            body: image_base64,
            cap_monster_module: module,
            recognising_threshold: None,
            case: None,
            numeric: None,
            math: None,
        }
    }

    pub fn set_numeric(mut self, numeric: bool) -> Self {
        if numeric {
            self.numeric = Some(1);
        } else {
            self.numeric = None;
        }
        self
    }

    set_key_option!(recognising_threshold, ImageToTextRecognisingThreshold);
    set_key_option!(case, bool);
    set_key_option!(math, bool);
}

#[derive(Deserialize)]
pub struct ImageToTextSolution {
    pub text: String,
}

impl_solver!(ImageToText, ImageToTextTask<'_>, ImageToTextSolution);

//////////////////////////////////////////////

pub struct HuntCaptcha;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HuntCaptchaMetadata<'a> {
    api_get_lib: &'a str,
    data: Option<&'a str>,
    widget_url: Option<&'a str>,
}

impl<'a> HuntCaptchaMetadata<'a> {
    pub fn x_hd_generation(api_get_lib: &'a str) -> Self {
        Self {
            api_get_lib,
            data: None,
            widget_url: None,
        }
    }

    pub fn meta_token(api_get_lib: &'a str, data: &'a str) -> Self {
        Self {
            api_get_lib,
            data: Some(data),
            widget_url: None,
        }
    }

    pub fn widget_url(api_get_lib: &'a str, widget_url: &'a str) -> Self {
        Self {
            api_get_lib,
            data: None,
            widget_url: Some(widget_url),
        }
    }
}

impl_task!(
    'a,
    HuntCaptchaTask,
    "CustomTask",
    {
        class: "HUNT",
    },
    {
        website_url: &'a str,
        metadata: HuntCaptchaMetadata<'a>,
        proxy_type: &'a str,
        proxy_address: &'a str,
        proxy_port: &'a str,
        proxy_login: &'a str,
        proxy_password: &'a str,
    },
    {
        user_agent: &'a str,
    }
);

#[derive(Deserialize)]
pub struct HuntCaptchaSolution {
    pub data: HuntCaptchaSolutionData,
}

#[derive(Deserialize)]
pub struct HuntCaptchaSolutionData {
    pub token: String,
}

impl_solver!(HuntCaptcha, HuntCaptchaTask<'_>, HuntCaptchaSolution);

//////////////////////////////////////////////

pub struct AlibabaCaptcha;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AlibabaCaptchaMetadata<'a> {
    scene_id: Option<&'a str>,
    prefix: Option<&'a str>,
    user_id: Option<&'a str>,
    user_user_id: Option<&'a str>,
    verify_type: Option<&'a str>,
    region: Option<&'a str>,
    #[serde(rename = "UserCertifyId")]
    user_certify_id: Option<&'a str>,
    api_get_lib: Option<&'a str>,
    punish_url: Option<&'a str>,
    cookie_required: Option<bool>,
}

impl<'a> AlibabaCaptchaMetadata<'a> {
    pub fn standard(scene_id: &'a str, prefix: &'a str) -> Self {
        Self {
            scene_id: Some(scene_id),
            prefix: Some(prefix),
            user_id: None,
            user_user_id: None,
            verify_type: None,
            region: None,
            user_certify_id: None,
            api_get_lib: None,
            punish_url: None,
            cookie_required: None,
        }
    }
    pub fn extended_params(
        scene_id: &'a str,
        prefix: &'a str,
        user_id: &'a str,
        user_user_id: &'a str,
        verify_type: &'a str,
        region: &'a str,
        user_certify_id: &'a str,
        api_get_lib: &'a str,
    ) -> Self {
        Self {
            scene_id: Some(scene_id),
            prefix: Some(prefix),
            user_id: Some(user_id),
            user_user_id: Some(user_user_id),
            verify_type: Some(verify_type),
            region: Some(region),
            user_certify_id: Some(user_certify_id),
            api_get_lib: Some(api_get_lib),
            punish_url: None,
            cookie_required: None,
        }
    }
    pub fn punish_url(punish_url: &'a str) -> Self {
        Self {
            scene_id: None,
            prefix: None,
            user_id: None,
            user_user_id: None,
            verify_type: None,
            region: None,
            user_certify_id: None,
            api_get_lib: None,
            punish_url: Some(punish_url),
            cookie_required: None,
        }
    }
    pub fn cookie_required(
        scene_id: &'a str,
        prefix: &'a str,
        user_id: &'a str,
        user_user_id: &'a str,
        verify_type: &'a str,
        region: &'a str,
        user_certify_id: &'a str,
        api_get_lib: &'a str,
    ) -> Self {
        Self {
            scene_id: Some(scene_id),
            prefix: Some(prefix),
            user_id: Some(user_id),
            user_user_id: Some(user_user_id),
            verify_type: Some(verify_type),
            region: Some(region),
            user_certify_id: Some(user_certify_id),
            api_get_lib: Some(api_get_lib),
            punish_url: None,
            cookie_required: Some(true),
        }
    }
}

impl_task!(
    'a,
    AlibabaCaptchaTask,
    "CustomTask",
    {
        class: "alibaba",
    },
    {
        website_url: &'a str,
        metadata: HuntCaptchaMetadata<'a>,
    },
    {
        user_agent: &'a str,
        proxy_type: &'a str,
        proxy_address: &'a str,
        proxy_port: &'a str,
        proxy_login: &'a str,
        proxy_password: &'a str,
    }
);

#[derive(Deserialize)]
#[serde(untagged)]
pub enum AlibabaCaptchaSolution {
    Token(AlibabaCaptchaSolutionToken),
    Cookie(AlibabaCaptchaSolutionCookie),
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlibabaCaptchaSolutionToken {
    pub data: AlibabaCaptchaSolutionTokenInner,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlibabaCaptchaSolutionTokenInner {
    pub tokens: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlibabaCaptchaSolutionCookie {
    pub domains: HashMap<String, AlibabaCaptchaSolutionCookieDomain>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlibabaCaptchaSolutionCookieDomain {
    pub cookies: HashMap<String, String>,
}

impl_solver!(
    AlibabaCaptcha,
    AlibabaCaptchaTask<'_>,
    AlibabaCaptchaSolution
);
