# ForwardingRuleEventValue

## Enum Variants

| Name | Description |
|---- | -----|
| Fixed | How one event is valued. &#x60;original&#x60; sends its own value. &#x60;fixed&#x60; sends &#x60;amount&#x60; in &#x60;currency&#x60;, even when the event came without a value. &#x60;percent&#x60; sends &#x60;amount&#x60; percent of its own value (10 sends 10%, rounded to cents) in its own currency, and leaves an event without a value without one. |
| Original | How one event is valued. &#x60;original&#x60; sends its own value. &#x60;fixed&#x60; sends &#x60;amount&#x60; in &#x60;currency&#x60;, even when the event came without a value. &#x60;percent&#x60; sends &#x60;amount&#x60; percent of its own value (10 sends 10%, rounded to cents) in its own currency, and leaves an event without a value without one. |
| Percent | How one event is valued. &#x60;original&#x60; sends its own value. &#x60;fixed&#x60; sends &#x60;amount&#x60; in &#x60;currency&#x60;, even when the event came without a value. &#x60;percent&#x60; sends &#x60;amount&#x60; percent of its own value (10 sends 10%, rounded to cents) in its own currency, and leaves an event without a value without one. |

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


