# AppLovinAdsPlatformData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**campaign_type** | Option<**CampaignType**> | Required for a new campaign. (enum: APP, WEB) | [optional]
**os** | Option<**Os**> | APP campaigns. Required. (enum: IOS, ANDROID) | [optional]
**package_name** | Option<**String**> | APP campaigns. Required. | [optional]
**itunes_id** | Option<**i32**> | iOS APP campaigns. Required. | [optional]
**website_url** | Option<**String**> | WEB campaigns. Required unless linkUrl is sent. | [optional]
**bidding_strategy** | Option<**BiddingStrategy**> | Defaults to CPI billing for a CPI goal, CPM billing otherwise. TARGET_GOAL_WITH_CPI_BILLING takes an APP campaign with a CPI goal only. Set at creation only. (enum: TARGET_GOAL_WITH_CPI_BILLING, AUTO_BIDDING_WITH_CPM_BILLING) | [optional]
**goal_type** | Option<**GoalType**> | APP takes all, WEB takes CPE, CPP and CHK_ROAS. Defaults from goal: app_promotion is CPI, conversions CPP, lead_generation CPE. Set at creation only. (enum: CPI, CPE, CPP, AD_ROAS, CHK_ROAS, BLD_ROAS) | [optional]
**goal_value** | Option<**f64**> | The goal for every country (a cost, or a ROAS ratio). APP limits: CPI below 200, CPE and CPP below 500, AD_ROAS at least 0.1, CHK_ROAS at least 0.01, BLD_ROAS at least 0.05. Send this or countryGoalValues. | [optional]
**country_goal_values** | Option<**std::collections::HashMap<String, f64>**> | Per-country goal values for targeted countries. | [optional]
**roas_day_target** | Option<**RoasDayTarget**> | Required for ROAS goals (and WEB CPP). APP takes DAY7 or DAY28, WEB DAY0 or DAY7. (enum: DAY0, DAY7, DAY28) | [optional]
**event_target** | Option<**String**> | Required for a CPE goal. | [optional]
**country_budgets** | Option<**std::collections::HashMap<String, f64>**> | Per-country daily budgets, instead of budgetAmount. AppLovin budgets are daily only. | [optional]
**tracking** | Option<[**models::AppLovinAdsPlatformDataTracking**](AppLovinAdsPlatformDataTracking.md)> |  | [optional]
**audience_strategy** | Option<**AudienceStrategy**> | WEB campaigns. (enum: UNIVERSAL, PROSPECTING, DISCOVERY) | [optional]
**assets** | Option<[**Vec<models::AppLovinAdsPlatformDataAssetsInner>**](AppLovinAdsPlatformDataAssetsInner.md)> | The creative set media: URLs Zernio uploads to AppLovin, or ids of assets already there. Needs a HOSTED_HTML asset, or an IMG_INTER_P image plus a VID_LONG_P or VID_SHORT_P video. | [optional]
**languages** | Option<**Vec<String>**> | Creative set languages as AppLovin names them. All languages by default. | [optional]
**brand_info** | Option<[**models::AppLovinAdsPlatformDataBrandInfo**](AppLovinAdsPlatformDataBrandInfo.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


