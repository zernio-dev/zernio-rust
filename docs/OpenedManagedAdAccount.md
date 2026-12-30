# OpenedManagedAdAccount

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**state** | **State** |  (enum: open, requested) | 
**account** | [**models::OpenedManagedAdAccountAccount**](OpenedManagedAdAccountAccount.md) |  | 
**managed_by_zernio** | **bool** | Always true. | 
**conversions** | Option<[**models::OpenedManagedAdAccountConversions**](OpenedManagedAdAccountConversions.md)> |  | [optional]
**waiting_for** | Option<**WaitingFor**> | `enrollment`: the workspace's application is not approved yet. `funding`: the request is saved. Add the amount in `message` to open the account automatically. `capacity`: queued, nothing needed now. `provisioning`: being created, usually minutes.  Without enough balance, `capacity` can change to `funding` when its turn comes. (enum: enrollment, capacity, provisioning, funding) | [optional]
**taking_longer** | Option<**bool**> | True when opening takes longer than usual; `message` says so. | [optional]
**message** | Option<**String**> | The sentence to show. | [optional]
**enrollment** | Option<[**models::OpenedManagedAdAccountEnrollment**](OpenedManagedAdAccountEnrollment.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


