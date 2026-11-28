use std::collections::HashMap;

use libsecret::{
    Collection, CollectionFlags, Item, ItemCreateFlags, Schema, SchemaAttributeType, SchemaFlags,
    SearchFlags, Service, ServiceFlags, Value, prelude::*,
};
use player_module::protected_store::MAX_SECRET_BYTES;

use super::{Bytes, Result, SecretRecord, StorageError, bounded, dbus_error};

async fn collection() -> Result<Collection> {
    let service = Service::get_future(ServiceFlags::NONE)
        .await
        .map_err(|error| dbus_error(&error, StorageError::Unavailable))?;
    let collection = Collection::for_alias_future(Some(&service), "default", CollectionFlags::NONE)
        .await
        .map_err(|error| dbus_error(&error, StorageError::Unreadable))?
        .ok_or(StorageError::Unavailable)?;
    if collection.is_locked() {
        return Err(StorageError::Locked);
    }
    Ok(collection)
}

async fn find(collection: &Collection, record: SecretRecord) -> Result<Option<Item>> {
    let mut items = collection
        .search_future(
            Some(&schema()),
            HashMap::from([("record", record.name())]),
            SearchFlags::ALL,
        )
        .await
        .map_err(|error| dbus_error(&error, StorageError::Unreadable))?;
    if items.len() > 1 {
        return Err(StorageError::Integrity);
    }
    let item = items.pop();
    if item.as_ref().is_some_and(ItemExt::is_locked) {
        return Err(StorageError::Locked);
    }
    Ok(item)
}

fn schema() -> Schema {
    Schema::new(
        crate::APP_ID,
        SchemaFlags::NONE,
        HashMap::from([("record", SchemaAttributeType::String)]),
    )
}

pub(super) async fn read(record: SecretRecord) -> Result<Option<Bytes>> {
    bounded(
        async {
            let collection = collection().await?;
            let Some(item) = find(&collection, record).await? else {
                return Ok(None);
            };
            item.load_secret_future()
                .await
                .map_err(|error| dbus_error(&error, StorageError::Unreadable))?;
            let data = Bytes::new(item.secret().ok_or(StorageError::Unreadable)?.get());
            if data.len() > MAX_SECRET_BYTES {
                return Err(StorageError::Integrity);
            }
            Ok(Some(data))
        },
        StorageError::Unreadable,
    )
    .await
}

pub(super) async fn write(record: SecretRecord, data: &[u8]) -> Result<()> {
    if data.len() > MAX_SECRET_BYTES {
        return Err(StorageError::Write);
    }
    let text = std::str::from_utf8(data).map_err(|_| StorageError::Write)?;
    bounded(
        async {
            let collection = collection().await?;
            let value = Value::new(text, "application/json");
            if let Some(item) = find(&collection, record).await? {
                item.set_secret_future(&value)
                    .await
                    .map_err(|error| dbus_error(&error, StorageError::Write))?;
            } else {
                Item::create_future(
                    &collection,
                    Some(&schema()),
                    HashMap::from([("record".into(), record.name())]),
                    &format!("Qobine Plasma Secure Test ({})", record.name()),
                    &value,
                    ItemCreateFlags::NONE,
                )
                .await
                .map_err(|error| dbus_error(&error, StorageError::Write))?;
            }
            Ok(())
        },
        StorageError::Write,
    )
    .await
}

pub(super) async fn remove(record: SecretRecord) -> Result<()> {
    bounded(
        async {
            let collection = collection().await?;
            if let Some(item) = find(&collection, record).await? {
                item.delete_future()
                    .await
                    .map_err(|error| dbus_error(&error, StorageError::Write))?;
            }
            Ok(())
        },
        StorageError::Write,
    )
    .await
}
