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
// package org.allbinary.game.input.mapping
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use crate::Enumeration;
use super::*;
// use crate::java::util::Enumeration::Enumeration;
use crate::org::allbinary::game::configuration::persistance::GamePersistanceStrings::GamePersistanceStrings;
use crate::org::allbinary::game::input::Input::Input;
use crate::org::allbinary::game::input::InputPersistance::InputPersistance;
use crate::org::allbinary::game::input::mapping::event::InputMappingEvent::InputMappingEvent;
use crate::org::allbinary::game::input::mapping::event::InputMappingEventListenerInterface::InputMappingEventListenerInterface;
use crate::org::allbinary::game::input::mapping::event::NullInputMappingEventListener::NullInputMappingEventListener;
use crate::org::allbinary::logic::NullUtil::NullUtil;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::communication::log::PreLogUtil::PreLogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::system::security::licensing::AbeClientInformationInterface::AbeClientInformationInterface;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::util::ABHashtable::ABHashtable;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::EnumerationUtil::EnumerationUtil;
use crate::java::lang::Exception::*;
use super::InputToGameKeyMapping::InputToGameKeyMapping;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

//GameInputPersistanceLibrary
pub struct PersistentInputMapping {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub enumerationUtil: Option<Rc<RefCell<EnumerationUtil>>>,
    pub inputMapping: Option<Rc<RefCell<InputToGameKeyMapping>>>,
    pub inputMappingEventListenerInterface: Option<Rc<RefCell<dyn InputMappingEventListenerInterface>>>,
    pub inputPersistance: Option<Rc<RefCell<InputPersistance>>>,
    pub inputMappingEvent: Option<Rc<RefCell<InputMappingEvent>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of PersistentInputMapping
impl crate::java::lang::JavaCycles::JavaTrace for PersistentInputMapping {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.enumerationUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.inputMapping, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.inputMappingEventListenerInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.inputPersistance, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.inputMappingEvent, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.enumerationUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.inputMapping);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.inputMappingEventListenerInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.inputPersistance);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.inputMappingEvent);
    }
}

pub static mut PersistentInputMapping_instance: std::cell::LazyCell<Option<Rc<RefCell<Box<dyn std::any::Any>>>>> = std::cell::LazyCell::new(|| ({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT.clone(); java_field }).clone());

impl PersistentInputMapping {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getNullInstance() -> Option<Rc<RefCell<dyn PersistentInputMappingDyn>>> {
        if match (&unsafe { PersistentInputMapping_instance.clone() }, &({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            unsafe { *PersistentInputMapping_instance = crate::java::lang::JavaSelf::java_box_reference(PersistentInputMapping::new({ let java_argument = ({ let java_field = jcall!(GamePersistanceStrings::getInstance()).SAVED_INPUT_CONFIGURATION_RECORD_ID.clone(); java_field }).clone(); java_argument })) };
        }
        return { let erased = (unsafe { PersistentInputMapping_instance.clone() }).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn PersistentInputMappingDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMapping>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn PersistentInputMappingDyn>>) }) };
    }
    

    pub fn new_struct(mut name: String) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(name);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut name: String) {
        let this: &mut Self = self;
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.enumerationUtil = EnumerationUtil::getInstance();
        this.inputMapping = InputToGameKeyMapping::new();
        this.inputMappingEventListenerInterface = crate::org::allbinary::game::input::mapping::event::NullInputMappingEventListener::NullInputMappingEventListener_NULL_INPUT_MAPPING_EVENT_LISTENER.with(Clone::clone).clone().map(|reference| reference as Rc<RefCell<dyn InputMappingEventListenerInterface>>);
        this.inputMappingEvent = InputMappingEvent::new(crate::java_into_object(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&*this))));
        this.inputPersistance = InputPersistance::new(name.clone());
    }

    pub fn new(mut name: String) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(name);
        this
    }
    

    pub fn getTotalMapped(&mut self) -> i32 {
        return jcall!({ let receiver = jcall!({ let java_arguments = (); crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn::getInputMapping(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).getHashtable(); receiver }).size();
    }
    

    pub fn isDefaultNew(&mut self) -> bool {
        return false;
    }
    

    pub fn getDefault(&mut self) -> Option<Rc<RefCell<InputToGameKeyMapping>>> {
        return InputToGameKeyMapping::getNullInstance();
    }
    

    // throws Exception
    pub fn setDefault(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>) {
        jcall!({ let java_arguments = (); crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn::getInputMapping(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).removeAll();
        jcall!({ let java_arguments = (); crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn::getInputMapping(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).addMapping({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn::getDefault(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument });
        { let java_arguments = (abeClientInformation.clone(),); crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn::save(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
    }
    

    // throws Exception
    pub fn update(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>) {
        jcall!(self.inputPersistance).deleteAll(abeClientInformation.clone());
        { let java_arguments = (abeClientInformation.clone(),); crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn::save(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
    }
    

    // throws Exception
    pub fn save(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>) {
        { let java_receiver = self.inputPersistance.clone(); let java_arguments = (abeClientInformation.clone(), { let java_argument = jcall!({ let java_arguments = (); crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn::getInputMapping(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).getHashtable(); java_argument },); jcall!(java_receiver).save(java_arguments.0, java_arguments.1); };
        { let java_receiver = self.inputMappingEvent.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn::getInputMapping(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); jcall!(java_receiver).setInputToGameKeyMapping(java_arguments.0); };
        if !crate::java::lang::JavaSelf::java_is_null(&({ let java_arguments = (); crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn::getInputMappingEventListenerInterface(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) })) {
            jcall!({ let java_arguments = (); crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn::getInputMappingEventListenerInterface(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).onInputMappingEvent(self.inputMappingEvent.clone());
        }
    }
    

    // throws Exception
    pub fn init(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>) {
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).INIT.clone(); java_field }).clone());
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            jcall!(self.inputPersistance).loadAll(abeClientInformation.clone());
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            PreLogUtil::putOE(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).INIT.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            jcall!(self.inputPersistance).deleteRecoreStore(abeClientInformation.clone());
            { let java_arguments = (abeClientInformation.clone(),); crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn::setDefault(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
            jcall!(self.inputPersistance).loadAll(abeClientInformation.clone());
            }
        }
        let mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = jcall!(self.inputPersistance).getList();
        let mut totalMappedTo: i32 = 0;
        let mut size: i32 = jcall!(list).size();
        let mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> = None;
        let mut enumeration: Option<Rc<RefCell<dyn Enumeration>>> = None;
        let mut mappedToInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>> = None;
        let mut gameActionInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>> = None;
        for index in (0..size) {
            hashtable = { let java_value = ({ let java_object = (jcall!(list).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); java_object.as_ref().and_then(|object| { let boxed = object.borrow(); boxed.downcast_ref::<Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>>().expect("ClassCastException").clone() }) }).clone(); java_value };
            enumeration = { let java_value = (jcall!(hashtable).keys()).clone(); java_value };
            while jcall!(self.enumerationUtil).hasMoreElements(enumeration.clone()) {
                mappedToInput = { let java_value = ({ let erased = (jcall!(self.enumerationUtil).nextElement(enumeration.clone())).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::game::input::Input::Input>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>) }) }).clone(); java_value };
                gameActionInput = { let java_value = ({ let erased = (jcall!(hashtable).get(crate::java::lang::JavaSelf::java_box_reference(mappedToInput.clone()))).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::game::input::Input::Input>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>) }) }).clone(); java_value };
                totalMappedTo += 1;
                jcall!({ let java_arguments = (); crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn::getInputMapping(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).add(gameActionInput.clone(), mappedToInput.clone());
            }
        }
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        jcall!(stringBuffer).append(String::from("End - Total Loaded Keys Mapped: "));
        { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn::getTotalMapped(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); jcall!(java_receiver).appendint(java_arguments.0); };
        jcall!(stringBuffer).append(String::from(" to: "));
        jcall!(stringBuffer).appendint(totalMappedTo.clone());
        { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).INIT.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
    }
    

    pub fn setInputMappingEventListenerInterface(&mut self, mut inputMappingEventListenerInterface: Option<Rc<RefCell<dyn InputMappingEventListenerInterface>>>) {
        self.inputMappingEventListenerInterface = inputMappingEventListenerInterface.clone();
    }
    

    pub fn getInputMappingEventListenerInterface(&mut self) -> Option<Rc<RefCell<dyn InputMappingEventListenerInterface>>> {
        return self.inputMappingEventListenerInterface.clone();
    }
    

    pub fn getInputMapping(&mut self) -> Option<Rc<RefCell<InputToGameKeyMapping>>> {
        return self.inputMapping.clone();
    }
    

    // throws Exception
    pub fn isDelete(&mut self, mut input: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>) -> bool {
        panic!("{:?}", format!("{}: {:?}", "Exception", (({ let java_field = jcall!(self.commonStrings).NOT_IMPLEMENTED.clone(); java_field }).clone())));
    }
    

    // throws Exception
    pub fn isSystemInput(&mut self, mut input: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>) -> bool {
        panic!("{:?}", format!("{}: {:?}", "Exception", (({ let java_field = jcall!(self.commonStrings).NOT_IMPLEMENTED.clone(); java_field }).clone())));
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " PersistentInputMapping ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            commonStrings: None,
            enumerationUtil: None,
            inputMapping: None,
            inputMappingEventListenerInterface: None,
            inputPersistance: None,
            inputMappingEvent: None,
        }
    }
}
pub trait PersistentInputMappingDyn: std::any::Any {
    fn as_PersistentInputMapping(&self) -> &PersistentInputMapping;
    fn as_PersistentInputMapping_mut(&mut self) -> &mut PersistentInputMapping;
    fn getTotalMapped(&mut self) -> i32 { PersistentInputMapping::getTotalMapped(self.as_PersistentInputMapping_mut()) }
    fn isDefaultNew(&mut self) -> bool { PersistentInputMapping::isDefaultNew(self.as_PersistentInputMapping_mut()) }
    fn getDefault(&mut self) -> Option<Rc<RefCell<InputToGameKeyMapping>>> { PersistentInputMapping::getDefault(self.as_PersistentInputMapping_mut()) }
    fn setDefault(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>) { PersistentInputMapping::setDefault(self.as_PersistentInputMapping_mut(), abeClientInformation) }
    fn update(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>) { PersistentInputMapping::update(self.as_PersistentInputMapping_mut(), abeClientInformation) }
    fn save(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>) { PersistentInputMapping::save(self.as_PersistentInputMapping_mut(), abeClientInformation) }
    fn init(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>) { PersistentInputMapping::init(self.as_PersistentInputMapping_mut(), abeClientInformation) }
    fn setInputMappingEventListenerInterface(&mut self, mut inputMappingEventListenerInterface: Option<Rc<RefCell<dyn InputMappingEventListenerInterface>>>) { PersistentInputMapping::setInputMappingEventListenerInterface(self.as_PersistentInputMapping_mut(), inputMappingEventListenerInterface) }
    fn getInputMappingEventListenerInterface(&mut self) -> Option<Rc<RefCell<dyn InputMappingEventListenerInterface>>> { PersistentInputMapping::getInputMappingEventListenerInterface(self.as_PersistentInputMapping_mut()) }
    fn getInputMapping(&mut self) -> Option<Rc<RefCell<InputToGameKeyMapping>>> { PersistentInputMapping::getInputMapping(self.as_PersistentInputMapping_mut()) }
    fn isDelete(&mut self, mut input: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>) -> bool { PersistentInputMapping::isDelete(self.as_PersistentInputMapping_mut(), input) }
    fn isSystemInput(&mut self, mut input: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>) -> bool { PersistentInputMapping::isSystemInput(self.as_PersistentInputMapping_mut(), input) }
}
impl PersistentInputMappingDyn for PersistentInputMapping {
    fn as_PersistentInputMapping(&self) -> &PersistentInputMapping { self }
    fn as_PersistentInputMapping_mut(&mut self) -> &mut PersistentInputMapping { self }
}


