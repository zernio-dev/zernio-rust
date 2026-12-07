# CreateZernioManagedAdAccountRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**profile_id** | **String** | The profile to open the account in. | 
**time_zone** | **String** | IANA time zone of the account, for example `Europe/Madrid`. Days of spend are counted in it. | 
**customer_legal_name** | **String** | The legal name of the business the ads are for. | 
**name** | Option<**String**> | The account's name. | [optional]
**end_advertiser_id** | Option<**String**> | Meta: the numeric id of your Facebook Page the ads are for. | [optional]
**dsa_payor** | Option<**String**> | Meta: who pays for the ads, as the EU Digital Services Act asks. | [optional]
**alert_email** | Option<**String**> | Where account alerts are emailed. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


