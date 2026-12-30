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
// package org.allbinary.game.configuration.feature
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::ChoiceGroup::ChoiceGroup;
use crate::javax::microedition::lcdui::Item::Item;
use crate::javax::microedition::lcdui::NullImage::NullImage;
use crate::org::allbinary::MIDPUtil::MIDPUtil;
use crate::org::allbinary::game::configuration::GameConfigurationGauge::GameConfigurationGauge;
use crate::org::allbinary::game::configuration::GameConfigurationUtil::GameConfigurationUtil;
use crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandForm;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::util::ABHashtable::ABHashtable;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::HashtableUtil::HashtableUtil;
use crate::java::lang::Exception::*;
use super::Features::Features;
use super::Feature::Feature;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct GameFeatureFormUtil {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub meUtil: Option<Rc<RefCell<MIDPUtil>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of GameFeatureFormUtil
impl crate::java::lang::JavaCycles::JavaTrace for GameFeatureFormUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.meUtil, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.meUtil);
    }
}

pub static GameFeatureFormUtil_instance: crate::JavaStatic<Option<Rc<RefCell<GameFeatureFormUtil>>>> = crate::JavaStatic::new(|| GameFeatureFormUtil::new());

impl GameFeatureFormUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            meUtil: None,
        };
        this.logUtil = LogUtil::getInstance();
        this.meUtil = MIDPUtil::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<GameFeatureFormUtil>>> {
        return GameFeatureFormUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn getChoiceGroup(&mut self, mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>, mut name: String, mut option: i32) -> Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::ChoiceGroup::ChoiceGroupDyn>>> {
        let mut stringMaker: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        let mut choiceGroup: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::ChoiceGroup::ChoiceGroupDyn>>> = ChoiceGroup::new4(name.clone(), option.clone(), { let java_argument = jcall!(StringUtil::getInstance()).getArrayInstance(); java_argument }, crate::javax::microedition::lcdui::NullImage::NullImage_NULL_IMAGE_ARRAY.with(Clone::clone).clone()).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::ChoiceGroup::ChoiceGroupDyn>>);
        let mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = { let erased = (jcall!(hashtable).get(crate::java_into_object(crate::java_into_object((name).clone())))).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::util::BasicArrayList::BasicArrayList>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>) }) };
        let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
        let mut ADD_CHOICE: String = String::from(": Adding Choice: ");
        let mut GET_CHOICE_GROUP: String = String::from("getChoiceGroup");
        let mut size: i32 = jcall!(list).size();
        for index in (0..size) {
            let mut gameFeature: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>> = { let erased = (jcall!(list).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::game::configuration::feature::Feature::Feature>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>) }) };
            { let java_receiver = stringMaker.clone(); let java_arguments = (0, jcall!(stringMaker).length(),); jcall!(java_receiver).delete(java_arguments.0, java_arguments.1); };
            { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(stringMaker).append(name.clone()).append(ADD_CHOICE.clone()).append({ let java_argument = jcall!(gameFeature).toString(); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), GET_CHOICE_GROUP.clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
            jcall!(choiceGroup).as_ChoiceGroup_mut().append({ let java_argument = jcall!(gameFeature).toString(); java_argument }, crate::javax::microedition::lcdui::NullImage::NullImage_NULL_IMAGE.with(Clone::clone).clone());
            if jcall!(features).isFeature(gameFeature.clone()) {
                jcall!(choiceGroup).as_ChoiceGroup_mut().setSelectedIndex(index.clone(), true);
            }
        }
        return choiceGroup.clone();
    }
    

    pub fn addChoiceGroup(&mut self, mut form: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandFormDyn>>>, mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>, mut option: i32) {
        let mut stringMaker: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        let mut ADDING_CHOICE_GROUP: String = String::from("Adding Choice Group: ");
        let mut ADD_CHOICE_GROUP: String = String::from("addChoiceGroup");
        let mut size: i32 = jcall!(hashtable).size();
        let mut objectArray: Vec<Option<Rc<RefCell<Box<dyn std::any::Any>>>>> = jcall!(HashtableUtil::getInstance()).getKeysAsArray(hashtable.clone());
        let mut name: String = String::new();
        for index in (0..size) {
            name = { let java_object = (objectArray[(index) as usize]).clone(); java_object.map(|object| object.borrow().downcast_ref::<String>().cloned().expect("ClassCastException: not a String")).unwrap_or_default() };
            { let java_receiver = stringMaker.clone(); let java_arguments = (0, jcall!(stringMaker).length(),); jcall!(java_receiver).delete(java_arguments.0, java_arguments.1); };
            { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(stringMaker).append(ADDING_CHOICE_GROUP.clone()).append(name.clone()).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ADD_CHOICE_GROUP.clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
            { let util = (self.meUtil).clone(); let form = (form).clone().map(|r| r as Rc<RefCell<dyn crate::javax::microedition::lcdui::Form::FormDyn>>); let item = (self.getChoiceGroup(hashtable.clone(), name.clone(), option.clone())).clone().map(|r| r as Rc<RefCell<dyn crate::javax::microedition::lcdui::Item::ItemDyn>>); let result = jcall!(util).appendItem(form, item); result };
        }
    }
    

    // throws Exception
    pub fn setDefault(&mut self, mut form: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandFormDyn>>>) {
        let mut size: i32 = jcall!(form).size();
        for index in (0..size) {
            let mut item: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Item::ItemDyn>>> = jcall!(form).get(index.clone());
            if crate::java::lang::JavaSelf::java_interface_cast::<crate::org::allbinary::game::configuration::GameConfigurationGauge::GameConfigurationGauge, _>(&(item)).is_some() {
                jcall!(GameConfigurationUtil::getInstance()).setDefault((item).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<GameConfigurationGauge>() }, "ClassCastException: not a GameConfigurationGauge"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<GameConfigurationGauge>) } }));
            } else if crate::java::lang::JavaSelf::java_interface_cast::<dyn crate::javax::microedition::lcdui::ChoiceGroup::ChoiceGroupDyn, _>(&(item)).is_some() {
                jcall!(GameFeatureUtil::GameFeatureUtil::getInstance()).setDefault((item).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::javax::microedition::lcdui::ChoiceGroup::ChoiceGroupDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class")));
            }
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " GameFeatureFormUtil ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            meUtil: None,
        }
    }
}

