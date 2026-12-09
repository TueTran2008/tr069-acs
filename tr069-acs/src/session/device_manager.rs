use crate::{
    model::{device::Device, ModelManager},
    session::device_actor::DeviceActor,
    soap::inform::Inform,
};
use dashmap::DashMap;
//use dioxus::dioxus_core::SpawnIfAsync;
use kameo::{
    actor::{ActorRef, Spawn},
    Reply,
};
use serde::Deserialize;

#[derive(Eq, Hash, PartialEq, Debug, Clone, Deserialize)]
pub struct DeviceKey {
    serial_number: String,
    oui: String,
    manufacture: String,
    product_class: String,
}

impl DeviceKey {
    pub fn from_inform(inform: &Inform) -> Option<Self> {
        let id = &inform.device_id;
        Some(Self {
            serial_number: id.serial_number.clone().unwrap_or_default(),
            oui: id.oui.clone().unwrap_or_default(),
            manufacture: id.manufacturer.clone().unwrap_or_default(),
            product_class: id.product_class.clone().unwrap_or_default(),
        })
    }
}

pub struct DeviceSessionManager {
    list_devices: DashMap<DeviceKey, ActorRef<DeviceActor>>,
    //session: DashMap<String /*UUID-cookies*/, DeviceKey>,
    mm: ModelManager,
}

impl DeviceSessionManager {
    pub async fn new() -> Self {
        let mm = ModelManager::new().await.unwrap();
        Self {
            list_devices: DashMap::new(),
            //session: DashMap::new(),
            mm,
        }
    }

    // A new session is added to the list when receiving Inform message
    //pub fn insert_session(&mut self, device_indentity: &DeviceKey) {
    //    tracing::debug!("Insert new session wih device id {:?} ", device_indentity);
    //    let new_device =
    //        DeviceActor::spawn(DeviceActor::new(device_indentity.clone(), self.mm.clone()));
    //    self.list_devices
    //        .insert(device_indentity.clone(), new_device);
    //}

    pub fn get(&self, id: &DeviceKey) -> Option<ActorRef<DeviceActor>> {
        self.list_devices.get(id).map(|entry| entry.value().clone())
    }

    pub fn get_or_register(&self, id: &DeviceKey) -> ActorRef<DeviceActor> {
        //self.list_devices.get(id).map(|entry| entry.value().clone())
        let mut entry = self
            .list_devices
            .entry(id.clone())
            .or_insert_with(|| DeviceActor::spawn(DeviceActor::new(id.clone(), self.mm.clone())));

        if entry.is_alive() == false {
            *entry = DeviceActor::spawn(DeviceActor::new(id.clone(), self.mm.clone()));
        }

        entry.clone() // Clone to drop the Ref from Dashmap
                      //if let Some(device_actor) = self.get(id) {
                      //    if device_actor.is_alive() = false {
                      //        //device_actor.into_value() =
                      //        DeviceActor::spawn(DeviceActor::new(device_indentity.clone(), self.mm.clone()))
                      //    }
                      //} else {
                      //    self.insert_session(id);
                      //    self.get(id).unwrap()
                      //}
    }
}
