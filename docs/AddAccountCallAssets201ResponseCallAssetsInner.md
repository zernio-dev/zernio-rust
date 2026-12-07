# AddAccountCallAssets201ResponseCallAssetsInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**country_code** | **String** | Two-letter ISO 3166-1 alpha-2 country code of the phone number, such as US. Sent to Google in upper case. | 
**phone_number** | **String** | The phone number people call, as you would dial it. Digits, spaces, +, -, . and parentheses. | 
**conversion_reporting_state** | Option<**ConversionReportingState**> | How calls from this asset count as conversions: the account's call conversion setting, the conversion action in conversionAction, or not at all. Google uses the account setting when omitted. (enum: USE_ACCOUNT_LEVEL_CALL_CONVERSION_ACTION, USE_RESOURCE_LEVEL_CALL_CONVERSION_ACTION, DISABLED) | [optional]
**conversion_action** | Option<**String**> | Conversion action resource name that counts calls from this asset. Required when conversionReportingState is USE_RESOURCE_LEVEL_CALL_CONVERSION_ACTION, and only allowed then. | [optional]
**ad_schedule** | Option<[**Vec<models::GoogleCallAssetScheduleWindow>**](GoogleCallAssetScheduleWindow.md)> | When the call asset can show. It shows at all times when omitted. | [optional]
**asset_id** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


