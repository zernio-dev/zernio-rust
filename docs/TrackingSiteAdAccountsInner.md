# TrackingSiteAdAccountsInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**account_id** | **String** | The connected ad platform account (`accountId` from the ad accounts list). | 
**ad_account_id** | Option<**String**> | `adAccountId` from the ad accounts list (null where it is null there). | 
**destination_id** | Option<**String**> | One of the ad account's `destinations`. Left out: its purchase destination, else one Zernio creates. | [optional]
**event_names** | Option<**Vec<String>**> | Event names to forward; null or left out forwards every event. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


