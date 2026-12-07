# GohighlevelSettingsAdsSetup

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**rule_takes_gohighlevel** | **bool** | A forwarding rule of the profile takes LeadConnector events (its sources include gohighlevel, or it has no sources filter). | 
**has_ad_account** | **bool** | The profile has an ad account that can receive conversions. Always true while ruleTakesGohighlevel is true. | 
**ad_accounts_to_choose** | [**Vec<models::GohighlevelSettingsAdsSetupAdAccountsToChooseInner>**](GohighlevelSettingsAdsSetupAdAccountsToChooseInner.md) | The ad accounts of each platform where the profile has several and no forwarding rule yet: pick one with a forwarding rule (createForwardingRule). Empty while ruleTakesGohighlevel is true. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


