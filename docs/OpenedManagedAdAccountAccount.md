# OpenedManagedAdAccountAccount

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** | The ad account by Zernio's id (`managedAdAccountId`). | 
**enrollment_id** | Option<**String**> | The business (application) the account was opened for. | [optional]
**account_id** | Option<**String**> | The ads account id to use with the other ads endpoints. Null until the account is open. | 
**platform** | **Platform** |  (enum: metaads, googleads) | 
**ad_account_id** | Option<**String**> | The ad account id on the network. Null until it is created. | 
**name** | **String** |  | 
**status** | [**models::ManagedAdAccountStatus**](ManagedAdAccountStatus.md) |  | 
**currency** | **String** |  | 
**time_zone** | **String** |  | 
**fee_bps** | **i32** | The Zernio fee on media spend, in basis points. Current managed ad spend has no platform fee. | 
**created_at** | **String** |  | 
**page_connection** | [**models::ManagedPageConnection**](ManagedPageConnection.md) |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


