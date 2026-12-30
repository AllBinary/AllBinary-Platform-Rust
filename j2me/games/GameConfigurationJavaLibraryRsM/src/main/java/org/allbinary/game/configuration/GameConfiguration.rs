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
// package org.allbinary.game.configuration
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::configuration::event::GameFeatureEvent::GameFeatureEvent;
use crate::org::allbinary::game::configuration::event::GameFeatureEventHandler::GameFeatureEventHandler;
use crate::org::allbinary::logic::java::bool::BooleanFactory::BooleanFactory;
use crate::org::allbinary::logic::math::SmallIntegerSingletonFactory::SmallIntegerSingletonFactory;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct GameConfiguration {
    pub name: String,
    pub defaultValue: Option<i32>,
    pub value: Option<i32>,
    pub minValue: Option<i32>,
    pub maxValue: Option<i32>,
    pub modifiable: Option<bool>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of GameConfiguration
impl crate::java::lang::JavaCycles::JavaTrace for GameConfiguration {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static GameConfiguration_MIN_VALUE: crate::JavaStatic<Option<i32>> = crate::JavaStatic::new(|| Some((i32::MIN.clone()) as i32));

impl GameConfiguration {
    

    pub fn new_struct(mut name: String, mut defaultValue: Option<i32>, mut minValue: Option<i32>, mut maxValue: Option<i32>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(name, defaultValue, minValue, maxValue);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut name: String, mut defaultValue: Option<i32>, mut minValue: Option<i32>, mut maxValue: Option<i32>) {
        let this: &mut Self = self;
        this.name = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone();
        this.defaultValue = jcall!(SmallIntegerSingletonFactory::getInstance()).getAt(0);
        this.value = GameConfiguration_MIN_VALUE.with(Clone::clone).clone();
        this.minValue = this.defaultValue.clone();
        this.maxValue = this.defaultValue.clone();
        this.modifiable = ({ let java_field = jcall!(BooleanFactory::getInstance()).TRUE.clone(); java_field }).clone();
        { let java_arguments = (name.clone(),); crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn::setName(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
        { let java_arguments = (defaultValue.clone(),); crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn::setDefaultValue(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
        this.value = { let java_arguments = (); crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn::getDefaultValue(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) };
        { let java_arguments = (minValue.clone(),); crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn::setMinValue(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
        { let java_arguments = (maxValue.clone(),); crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn::setMaxValue(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
        jcall!(jcall!(GameConfigurationSingleton::GameConfigurationSingleton::getInstance()).getHashtable()).put(crate::java_into_object({ let java_arguments = (); crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn::getName(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) }), crate::java_into_object(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>(crate::java::lang::JavaSelf::java_self_address(&*this))));
    }

    pub fn new(mut name: String, mut defaultValue: Option<i32>, mut minValue: Option<i32>, mut maxValue: Option<i32>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(Rc::new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(name, defaultValue, minValue, maxValue);
        this
    }
    

    // throws Exception
    pub fn setValue(&mut self, mut value: Option<i32>) {
        if self.value != value {
            let mut oldValue: Option<i32> = self.value.clone();
            self.value = value.clone();
            jcall!(GameFeatureEventHandler::getInstance()).fireEvent(GameFeatureEvent::new(crate::java_into_object(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))), { let java_argument = jcall!(StringMaker::new()).append(self.name.clone()).append(String::from(" value: from: ")).appendint(((oldValue).unwrap() as i32)).append(String::from(" to ")).appendint(((self.value).unwrap() as i32)).toString(); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>));
        }
    }
    

    pub fn getValue(&mut self) -> Option<i32> {
        return self.value.clone();
    }
    

    pub fn setMaxValue(&mut self, mut maxValue: Option<i32>) {
        self.maxValue = maxValue.clone();
    }
    

    pub fn getMaxValue(&mut self) -> Option<i32> {
        return self.maxValue.clone();
    }
    

    pub fn setMinValue(&mut self, mut minValue: Option<i32>) {
        self.minValue = minValue.clone();
    }
    

    pub fn getMinValue(&mut self) -> Option<i32> {
        return self.minValue.clone();
    }
    

    pub fn setName(&mut self, mut name: String) {
        self.name = name.clone();
    }
    

    pub fn getName(&mut self) -> String {
        return self.name.clone();
    }
    

    pub fn setDefaultValue(&mut self, mut defaultValue: Option<i32>) {
        self.defaultValue = defaultValue.clone();
    }
    

    pub fn getDefaultValue(&mut self) -> Option<i32> {
        return self.defaultValue.clone();
    }
    

    // throws Exception
    pub fn setDefault(&mut self) {
        { let java_arguments = ({ let java_arguments = (); crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn::getDefaultValue(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) },); crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn::setValue(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
    }
    

    pub fn toString(&mut self) -> String {
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        jcall!(stringBuffer).append(String::from("Name: "));
        jcall!(stringBuffer).append(self.name.clone());
        jcall!(stringBuffer).append(String::from(" Min: "));
        jcall!(stringBuffer).appendint({ let java_argument = (({ let java_arguments = (); crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn::getMinValue(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).unwrap() as i32); java_argument });
        jcall!(stringBuffer).append(String::from(" Max: "));
        jcall!(stringBuffer).appendint({ let java_argument = (({ let java_arguments = (); crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn::getMaxValue(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).unwrap() as i32); java_argument });
        jcall!(stringBuffer).append(String::from(" Value: "));
        jcall!(stringBuffer).appendint({ let java_argument = (({ let java_arguments = (); crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn::getValue(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).unwrap() as i32); java_argument });
        jcall!(stringBuffer).append(String::from(" Default: "));
        jcall!(stringBuffer).appendint({ let java_argument = (({ let java_arguments = (); crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn::getDefaultValue(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).unwrap() as i32); java_argument });
        jcall!(stringBuffer).append(String::from(" Modifiable: "));
        jcall!(stringBuffer).appendboolean({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn::isModifiable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }.unwrap(); java_argument });
        return jcall!(stringBuffer).toString();
    }
    

    pub fn setModifiable(&mut self, mut modifiable: Option<bool>) {
        self.modifiable = modifiable.clone();
    }
    

    pub fn isModifiable(&mut self) -> Option<bool> {
        return self.modifiable.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " GameConfiguration ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::configuration::GameConfiguration::GameConfigurationDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            name: String::new(),
            defaultValue: None,
            value: None,
            minValue: None,
            maxValue: None,
            modifiable: None,
        }
    }
}
pub trait GameConfigurationDyn: std::any::Any {
    fn as_GameConfiguration(&self) -> &GameConfiguration;
    fn as_GameConfiguration_mut(&mut self) -> &mut GameConfiguration;
    fn setValue(&mut self, mut value: Option<i32>) { GameConfiguration::setValue(self.as_GameConfiguration_mut(), value) }
    fn getValue(&mut self) -> Option<i32> { GameConfiguration::getValue(self.as_GameConfiguration_mut()) }
    fn setMaxValue(&mut self, mut maxValue: Option<i32>) { GameConfiguration::setMaxValue(self.as_GameConfiguration_mut(), maxValue) }
    fn getMaxValue(&mut self) -> Option<i32> { GameConfiguration::getMaxValue(self.as_GameConfiguration_mut()) }
    fn setMinValue(&mut self, mut minValue: Option<i32>) { GameConfiguration::setMinValue(self.as_GameConfiguration_mut(), minValue) }
    fn getMinValue(&mut self) -> Option<i32> { GameConfiguration::getMinValue(self.as_GameConfiguration_mut()) }
    fn setName(&mut self, mut name: String) { GameConfiguration::setName(self.as_GameConfiguration_mut(), name) }
    fn getName(&mut self) -> String { GameConfiguration::getName(self.as_GameConfiguration_mut()) }
    fn setDefaultValue(&mut self, mut defaultValue: Option<i32>) { GameConfiguration::setDefaultValue(self.as_GameConfiguration_mut(), defaultValue) }
    fn getDefaultValue(&mut self) -> Option<i32> { GameConfiguration::getDefaultValue(self.as_GameConfiguration_mut()) }
    fn setDefault(&mut self) { GameConfiguration::setDefault(self.as_GameConfiguration_mut()) }
    fn toString(&mut self) -> String { GameConfiguration::toString(self.as_GameConfiguration_mut()) }
    fn setModifiable(&mut self, mut modifiable: Option<bool>) { GameConfiguration::setModifiable(self.as_GameConfiguration_mut(), modifiable) }
    fn isModifiable(&mut self) -> Option<bool> { GameConfiguration::isModifiable(self.as_GameConfiguration_mut()) }
}
impl GameConfigurationDyn for GameConfiguration {
    fn as_GameConfiguration(&self) -> &GameConfiguration { self }
    fn as_GameConfiguration_mut(&mut self) -> &mut GameConfiguration { self }
}


