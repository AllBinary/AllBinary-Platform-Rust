//
// AllBinary Open License Version 1
// Copyright (c) 2011 AllBinary
// 
// By agreeing to this license you and any business entity you represent are
// legally bound to the AllBinary Open License Version 1 legal agreement.
// 
// You may obtain the AllBinary Open License Version 1 legal agreement from
// AllBinary or the root directory of AllBinary's AllBinary Platform repository.
// 
// Created By: Travis Berthelot
//  
// Generated Code Do Not Modify
// package org.allbinary.game.configuration.persistance
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
// use crate::java::io::ByteArrayInputStream::ByteArrayInputStream;
// use crate::java::io::ByteArrayOutputStream::ByteArrayOutputStream;
use crate::java::io::DataInputStream::DataInputStream;
use crate::java::io::DataOutputStream::DataOutputStream;
use crate::javax::microedition::rms::RecordEnumeration::RecordEnumeration;
use crate::javax::microedition::rms::RecordStore::RecordStore;
use crate::org::allbinary::TsUtil::TsUtil;
use crate::org::allbinary::logic::communication::log::PreLogUtil::PreLogUtil;
use crate::org::allbinary::logic::math::SmallIntegerSingletonFactory::SmallIntegerSingletonFactory;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::logic::system::security::licensing::AbeClientInformationInterface::AbeClientInformationInterface;
use crate::org::allbinary::string::CommonSeps::CommonSeps;
use crate::org::allbinary::util::ABHashtable::ABHashtable;
use crate::org::allbinary::util::HashtableUtil::HashtableUtil;
use crate::java::lang::Exception::*;
use super::BasicPersitance::BasicPersitance;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct KeyValuePersistance {
    pub base: BasicPersitance,
    pub tsUtil: Option<Rc<RefCell<TsUtil>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of KeyValuePersistance
impl crate::java::lang::JavaCycles::JavaTrace for KeyValuePersistance {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.tsUtil, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.tsUtil);
    }
}


impl KeyValuePersistance {
    

    pub fn new_struct(mut recordId: String) -> Self {
        let mut this = Self {
            base: BasicPersitance::new_struct(recordId.clone()),
            tsUtil: None,
        };
        this.tsUtil = TsUtil::getInstance();
        // super(...) is in the struct literal above
        this
    }

    pub fn new(mut recordId: String) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(recordId)))))
    }
    

    // throws Exception
    pub fn loadAll(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>) {
        self.loadAllSize(abeClientInformation.clone(), 1);
    }
    

    // throws Exception
    pub fn loadAllSize(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>, mut size: i32) {
        let mut recordStore: Option<Rc<RefCell<dyn crate::javax::microedition::rms::RecordStore::RecordStoreDyn>>> = unsafe { crate::org::allbinary::game::configuration::persistance::NullRecordStore::NullRecordStore_NULL_RECORD_STORE.clone() }.clone().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::rms::RecordStore::RecordStoreDyn>>);
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            recordStore = { let java_value = (RecordStore::openRecordStore({ let java_argument = self.getRecordId(abeClientInformation.clone()); java_argument }, true)).clone(); java_value };
            let mut recordEnum: Option<Rc<RefCell<dyn RecordEnumeration>>> = { use crate::org::microemu::util::RecordStoreImpl::RecordStoreImpl; let receiver = (recordStore).clone(); if let Some(store) = crate::java::lang::JavaSelf::java_interface_cast::<RecordStoreImpl, _>(&receiver) { RecordStoreImpl::enumerateRecordsOnReference(Some(store), unsafe { crate::org::allbinary::game::configuration::persistance::NullRecordFilter::NullRecordFilter_NULL_RECORD_FILTER.clone() }.clone().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::rms::RecordFilter::RecordFilter>>), crate::org::allbinary::game::configuration::persistance::NullRecordComparator::NullRecordComparator_NULL_RECORD_COMPARATOR.with(Clone::clone).clone().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::rms::RecordComparator::RecordComparator>>), true) } else { jcall!(receiver).enumerateRecords(unsafe { crate::org::allbinary::game::configuration::persistance::NullRecordFilter::NullRecordFilter_NULL_RECORD_FILTER.clone() }.clone().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::rms::RecordFilter::RecordFilter>>), crate::org::allbinary::game::configuration::persistance::NullRecordComparator::NullRecordComparator_NULL_RECORD_COMPARATOR.with(Clone::clone).clone().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::rms::RecordComparator::RecordComparator>>), true) } };
            let mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> = None;
            let mut name: String = String::new();
            let mut value: String = String::new();
            let mut smallIntegerSingletonFactory: Option<Rc<RefCell<SmallIntegerSingletonFactory>>> = SmallIntegerSingletonFactory::getInstance();
            let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
            let mut recordAsBytes: Vec<i8> = Vec::new();
            let mut byteArrayInputStream: Option<Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>> = None;
            let mut inputStream: Option<Rc<RefCell<DataInputStream>>> = None;
            while jcall!(recordEnum).hasNextElement() {
                let mut id: i32 = jcall!(recordEnum).nextRecordId();
                { let java_receiver = stringBuffer.clone(); let java_arguments = (0, jcall!(stringBuffer).length(),); jcall!(java_receiver).delete(java_arguments.0, java_arguments.1); };
                { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(stringBuffer).append(({ let java_field = jcall!(self.persistanceStrings).LOADING_ID.clone(); java_field }).clone()).appendint(id.clone()).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.persistanceStrings).LOAD_ALL.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
                recordAsBytes = { let java_value = (jcall!(self.tsUtil).getRecord(crate::java_into_object(recordStore.clone()), id.clone())).clone(); java_value };
                if !recordAsBytes.is_empty() {
                    byteArrayInputStream = crate::java::io::InputStream::InputStream::new1(recordAsBytes.clone()).map(|reference| reference as Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>);
                    inputStream = DataInputStream::new(byteArrayInputStream.clone());
                    hashtable = ABHashtable::new();
                    for index in (0..size) {
                        name = { let java_value = (jcall!(inputStream).readUTF()).clone(); java_value };
                        jcall!(inputStream).readUTF();
                        value = { let java_value = (jcall!(inputStream).readUTF()).clone(); java_value };
                        jcall!(hashtable).put(crate::java_into_object(name.clone()), crate::java_into_object(value.clone()));
                    }
                    jcall!(self.valueList).add(crate::java::lang::JavaSelf::java_box_reference(hashtable.clone()));
                    { let java_receiver = self.idList.clone(); let java_arguments = ({ let java_argument = crate::java_into_object(jcall!(smallIntegerSingletonFactory).getAt(id.clone())); java_argument },); jcall!(java_receiver).add(java_arguments.0); };
                }
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            panic!("{:?}", e);
            }
        }
        { // finally
            if !crate::java::lang::JavaSelf::java_is_null(&(recordStore)) {
                PreLogUtil::put(({ let java_field = jcall!(self.persistanceStrings).CLOSING_RECORDSTORE.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.persistanceStrings).LOAD_ALL.clone(); java_field }).clone());
                jcall!(recordStore).closeRecordStore();
            }
        }
    }
    

    // throws Exception
    pub fn save(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>, mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>) {
        let mut recordStore: Option<Rc<RefCell<dyn crate::javax::microedition::rms::RecordStore::RecordStoreDyn>>> = unsafe { crate::org::allbinary::game::configuration::persistance::NullRecordStore::NullRecordStore_NULL_RECORD_STORE.clone() }.clone().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::rms::RecordStore::RecordStoreDyn>>);
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(({ let java_field = jcall!(self.persistanceStrings).SAVING.clone(); java_field }).clone()).append({ let java_argument = jcall!(StringUtil::getInstance()).toString(crate::java_into_object(hashtable.clone())); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).SAVE.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
            recordStore = { let java_value = (RecordStore::openRecordStore({ let java_argument = self.getRecordId(abeClientInformation.clone()); java_argument }, true)).clone(); java_value };
            let mut byteArrayOutputStream: Option<Rc<RefCell<crate::java::io::OutputStream::OutputStream>>> = crate::java::io::OutputStream::OutputStream::new();
            let mut outputStream: Option<Rc<RefCell<DataOutputStream>>> = DataOutputStream::new(byteArrayOutputStream.clone());
            let mut value: String = String::new();
            let mut commonSeps: Option<Rc<RefCell<CommonSeps>>> = CommonSeps::getInstance();
            let mut objectArray: Vec<Option<Rc<RefCell<Box<dyn std::any::Any>>>>> = jcall!(HashtableUtil::getInstance()).getKeysAsArray(hashtable.clone());
            let mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>> = None;
            let mut size: i32 = (objectArray.len() as i32).clone();
            for index in (0..size) {
                jcall!(outputStream).writeUTF({ let java_object = (objectArray[(index) as usize]).clone(); java_object.map(|object| object.borrow().downcast_ref::<String>().cloned().expect("ClassCastException: not a String")).unwrap_or_default() });
                jcall!(outputStream).writeUTF(({ let java_field = jcall!(commonSeps).EQUALS.clone(); java_field }).clone());
                anyType = (objectArray[(index) as usize]).clone();
                value = { let java_value = ({ let java_object = (jcall!(hashtable).get(anyType.clone())).clone(); java_object.map(|object| object.borrow().downcast_ref::<String>().cloned().expect("ClassCastException: not a String")).unwrap_or_default() }).clone(); java_value };
                jcall!(outputStream).writeUTF(value.clone());
            }
            let mut tsUtil: Option<Rc<RefCell<TsUtil>>> = TsUtil::getInstance();
            let mut savedGameBytes: Vec<i8> = jcall!(tsUtil).getByteArray(jcall!(byteArrayOutputStream).toString());
            jcall!(recordStore).addRecord(savedGameBytes.clone(), 0, (savedGameBytes.len() as i32).clone());
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            panic!("{:?}", e);
            }
        }
        { // finally
            if !crate::java::lang::JavaSelf::java_is_null(&(recordStore)) {
                PreLogUtil::put(({ let java_field = jcall!(self.persistanceStrings).CLOSING_RECORDSTORE.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).SAVE.clone(); java_field }).clone());
                jcall!(recordStore).closeRecordStore();
            }
        }
    }
    

    pub fn get(&mut self, mut index: i32) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> {
        let mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> = { let java_object = (jcall!(self.valueList).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); java_object.as_ref().and_then(|object| { let boxed = object.borrow(); boxed.downcast_ref::<Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>>().expect("ClassCastException").clone() }) };
        return hashtable.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " KeyValuePersistance BasicPersitance ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::configuration::persistance::KeyValuePersistance::KeyValuePersistanceDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::configuration::persistance::KeyValuePersistance::KeyValuePersistanceDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::configuration::persistance::BasicPersitance::BasicPersitanceDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::configuration::persistance::BasicPersitance::BasicPersitanceDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " KeyValuePersistance BasicPersitance ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::configuration::persistance::BasicPersitance::BasicPersitanceDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::configuration::persistance::BasicPersitance::BasicPersitanceDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: BasicPersitance::default_struct(),
            tsUtil: None,
        }
    }
}
impl std::ops::Deref for KeyValuePersistance {
    type Target = BasicPersitance;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for KeyValuePersistance {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait KeyValuePersistanceDyn: crate::org::allbinary::game::configuration::persistance::BasicPersitance::BasicPersitanceDyn {
    fn as_KeyValuePersistance(&self) -> &KeyValuePersistance;
    fn as_KeyValuePersistance_mut(&mut self) -> &mut KeyValuePersistance;
    fn loadAll(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>) { KeyValuePersistance::loadAll(self.as_KeyValuePersistance_mut(), abeClientInformation) }
    fn loadAllSize(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>, mut size: i32) { KeyValuePersistance::loadAllSize(self.as_KeyValuePersistance_mut(), abeClientInformation, size) }
    fn save(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>, mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>) { KeyValuePersistance::save(self.as_KeyValuePersistance_mut(), abeClientInformation, hashtable) }
    fn get(&mut self, mut index: i32) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> { KeyValuePersistance::get(self.as_KeyValuePersistance_mut(), index) }
}
impl KeyValuePersistanceDyn for KeyValuePersistance {
    fn as_KeyValuePersistance(&self) -> &KeyValuePersistance { self }
    fn as_KeyValuePersistance_mut(&mut self) -> &mut KeyValuePersistance { self }
}

impl crate::org::allbinary::game::configuration::persistance::BasicPersitance::BasicPersitanceDyn for KeyValuePersistance {
    fn as_BasicPersitance(&self) -> &crate::org::allbinary::game::configuration::persistance::BasicPersitance::BasicPersitance { &self.base }
    fn as_BasicPersitance_mut(&mut self) -> &mut crate::org::allbinary::game::configuration::persistance::BasicPersitance::BasicPersitance { &mut self.base }
}


