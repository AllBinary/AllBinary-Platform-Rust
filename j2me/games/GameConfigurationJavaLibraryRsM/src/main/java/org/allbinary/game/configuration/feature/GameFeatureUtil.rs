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
use crate::Enumeration;
use super::*;
// use crate::java::util::Enumeration::Enumeration;
use crate::javax::microedition::lcdui::ChoiceGroup::ChoiceGroup;
use crate::org::allbinary::TsUtil::TsUtil;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::string::CommonLabels::CommonLabels;
use crate::org::allbinary::util::ABHashtable::ABHashtable;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::EnumerationUtil::EnumerationUtil;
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

pub struct GameFeatureUtil {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub tsUtil: Option<Rc<RefCell<TsUtil>>>,
    pub enumerationUtil: Option<Rc<RefCell<EnumerationUtil>>>,
    pub ON_GAME_FEATURE_CHANGE: String,
    pub GAME_FEATURE_CHANGED: String,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of GameFeatureUtil
impl crate::java::lang::JavaCycles::JavaTrace for GameFeatureUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.tsUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.enumerationUtil, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.tsUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.enumerationUtil);
    }
}

pub static GameFeatureUtil_instance: crate::JavaStatic<Option<Rc<RefCell<GameFeatureUtil>>>> = crate::JavaStatic::new(|| GameFeatureUtil::new());

impl GameFeatureUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            tsUtil: None,
            enumerationUtil: None,
            ON_GAME_FEATURE_CHANGE: String::new(),
            GAME_FEATURE_CHANGED: String::new(),
        };
        this.logUtil = LogUtil::getInstance();
        this.tsUtil = TsUtil::getInstance();
        this.enumerationUtil = EnumerationUtil::getInstance();
        this.ON_GAME_FEATURE_CHANGE = String::from("onGameFeatureChange");
        this.GAME_FEATURE_CHANGED = String::from("Game Feature Changed: ");
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<GameFeatureUtil>>> {
        return GameFeatureUtil_instance.with(Clone::clone).clone();
    }
    

    // throws Exception
    pub fn setDefault(&mut self, mut choiceGroup: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::ChoiceGroup::ChoiceGroupDyn>>>) {
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        let mut METHOD_NAME: String = String::from("setDefault");
        let mut SELECTED_ARRAY_RETURN: String = String::from("selectedArray_return[");
        let mut SELECTED_SEP: String = String::from("] = ");
        let mut selectedArray_return: Vec<bool> = vec![false; ({ let java_arguments = (); crate::javax::microedition::lcdui::Choice::Choice::size(jcall!(choiceGroup)) }) as usize];
        let mut total: i32 = { let java_arguments = (selectedArray_return.clone(),); crate::javax::microedition::lcdui::Choice::Choice::getSelectedFlags(jcall!(choiceGroup), java_arguments.0) };
        jcall!(stringBuffer).append(String::from("Multiple Total Choices: "));
        jcall!(stringBuffer).appendint(total.clone());
        { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), METHOD_NAME.clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
        for index in (0..(selectedArray_return.len() as i32)) {
            let mut isSelected: bool = selectedArray_return[(index) as usize].clone();
            { let java_receiver = stringBuffer.clone(); let java_arguments = (0, jcall!(stringBuffer).length(),); jcall!(java_receiver).delete(java_arguments.0, java_arguments.1); };
            jcall!(stringBuffer).append(SELECTED_ARRAY_RETURN.clone());
            jcall!(stringBuffer).appendint(index.clone());
            jcall!(stringBuffer).append(SELECTED_SEP.clone());
            jcall!(stringBuffer).appendboolean(isSelected.clone());
            { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), METHOD_NAME.clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
            let mut selectedChoiceLabel: String = { let java_arguments = (index.clone(),); crate::javax::microedition::lcdui::Choice::Choice::getString(jcall!(choiceGroup), java_arguments.0) };
            let mut gameFeature: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>> = Feature::getInstance(selectedChoiceLabel.clone());
            if jcall!(features).isDefault(gameFeature.clone()) {
                jcall!(features).add(gameFeature.clone());
                { let java_arguments = (index.clone(), true,); crate::javax::microedition::lcdui::Choice::Choice::setSelectedIndex(jcall!(choiceGroup), java_arguments.0, java_arguments.1) };
            } else {
                jcall!(features).remove(gameFeature.clone());
                { let java_arguments = (index.clone(), false,); crate::javax::microedition::lcdui::Choice::Choice::setSelectedIndex(jcall!(choiceGroup), java_arguments.0, java_arguments.1) };
            }
        }
    }
    

    // throws Exception
    pub fn updateMultiple(&mut self, mut choiceGroup: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::ChoiceGroup::ChoiceGroupDyn>>>) {
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        let mut METHOD_NAME: String = String::from("updateMultiple");
        let mut SELECTED_ARRAY_RETURN: String = String::from("selectedArray_return[");
        let mut SELECTED_SEP: String = String::from("] = ");
        let mut selectedArray_return: Vec<bool> = vec![false; ({ let java_arguments = (); crate::javax::microedition::lcdui::Choice::Choice::size(jcall!(choiceGroup)) }) as usize];
        let mut total: i32 = { let java_arguments = (selectedArray_return.clone(),); crate::javax::microedition::lcdui::Choice::Choice::getSelectedFlags(jcall!(choiceGroup), java_arguments.0) };
        jcall!(stringBuffer).append(String::from("Multiple Total Choices: "));
        jcall!(stringBuffer).appendint(total.clone());
        { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), METHOD_NAME.clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
        for index in (0..(selectedArray_return.len() as i32)) {
            let mut isSelected: bool = selectedArray_return[(index) as usize].clone();
            { let java_receiver = stringBuffer.clone(); let java_arguments = (0, jcall!(stringBuffer).length(),); jcall!(java_receiver).delete(java_arguments.0, java_arguments.1); };
            jcall!(stringBuffer).append(SELECTED_ARRAY_RETURN.clone());
            jcall!(stringBuffer).appendint(index.clone());
            jcall!(stringBuffer).append(SELECTED_SEP.clone());
            jcall!(stringBuffer).appendboolean(isSelected.clone());
            { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), METHOD_NAME.clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
            let mut selectedChoiceLabel: String = { let java_arguments = (index.clone(),); crate::javax::microedition::lcdui::Choice::Choice::getString(jcall!(choiceGroup), java_arguments.0) };
            let mut gameFeature: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>> = Feature::getInstance(selectedChoiceLabel.clone());
            if !isSelected && jcall!(features).isFeature(gameFeature.clone()) {
                jcall!(features).remove(gameFeature.clone());
            } else if isSelected && !jcall!(features).isFeature(gameFeature.clone()) {
                jcall!(features).add(gameFeature.clone());
            }
        }
    }
    

    // throws Exception
    pub fn updateExclusiveForChoiceGroup(&mut self, mut choiceGroup: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::ChoiceGroup::ChoiceGroupDyn>>>) {
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        let mut METHOD_NAME: String = String::from("updateExclusive");
        let mut SELECTED_ARRAY_RETURN: String = String::from("selectedArray_return[");
        let mut SELECTED_SEP: String = String::from("] = ");
        let mut selectedArray_return: Vec<bool> = vec![false; ({ let java_arguments = (); crate::javax::microedition::lcdui::Choice::Choice::size(jcall!(choiceGroup)) }) as usize];
        let mut total: i32 = { let java_arguments = (selectedArray_return.clone(),); crate::javax::microedition::lcdui::Choice::Choice::getSelectedFlags(jcall!(choiceGroup), java_arguments.0) };
        jcall!(stringBuffer).append(String::from("Exclusive Total Choices: 1=="));
        jcall!(stringBuffer).appendint(total.clone());
        { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), METHOD_NAME.clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        for index in (0..(selectedArray_return.len() as i32)) {
            let mut isSelected: bool = selectedArray_return[(index) as usize].clone();
            { let java_receiver = stringBuffer.clone(); let java_arguments = (0, jcall!(stringBuffer).length(),); jcall!(java_receiver).delete(java_arguments.0, java_arguments.1); };
            jcall!(stringBuffer).append(SELECTED_ARRAY_RETURN.clone());
            jcall!(stringBuffer).appendint(index.clone());
            jcall!(stringBuffer).append(SELECTED_SEP.clone());
            jcall!(stringBuffer).appendboolean(isSelected.clone());
            { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), METHOD_NAME.clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
            if isSelected {
                let mut selectedChoiceLabel: String = { let java_arguments = (index.clone(),); crate::javax::microedition::lcdui::Choice::Choice::getString(jcall!(choiceGroup), java_arguments.0) };
                self.updateExclusive(selectedChoiceLabel.clone());
            }
        }
    }
    

    pub fn isExclusive(&mut self, mut itemLabel: String) -> bool {
        let mut enumeration: Option<Rc<RefCell<dyn Enumeration>>> = jcall!({ let receiver = jcall!(GameFeatureChoiceGroups::GameFeatureChoiceGroups::getExclusiveInstance()).get(); receiver }).keys();
        let mut name: String = String::new();
        while jcall!(self.enumerationUtil).hasMoreElements(enumeration.clone()) {
            name = { let java_value = ({ let java_object = (jcall!(self.enumerationUtil).nextElement(enumeration.clone())).clone(); java_object.map(|object| object.borrow().downcast_ref::<String>().cloned().expect("ClassCastException: not a String")).unwrap_or_default() }).clone(); java_value };
            if { let left = (itemLabel).clone(); let right = (name).clone(); let mut left_units = left.encode_utf16(); let mut right_units = right.encode_utf16(); loop { match (left_units.next(), right_units.next()) { (Some(a), Some(b)) if a != b => break a as i32 - b as i32, (Some(_), Some(_)) => {}, (None, None) => break 0, _ => break left.encode_utf16().count() as i32 - right.encode_utf16().count() as i32 } } } == 0 {
                return true;
            }
        }
        return false;
    }
    

    // throws Exception
    pub fn updateExclusive(&mut self, mut selectedChoiceLabel: String) {
        { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(({ let java_field = jcall!(CommonLabels::getInstance()).ITEM_LABEL.clone(); java_field }).clone()).append(selectedChoiceLabel.clone()).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("updateExclusive"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        let mut gameFeature: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>> = Feature::getInstance(selectedChoiceLabel.clone());
        let mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> = jcall!(GameFeatureChoiceGroups::GameFeatureChoiceGroups::getExclusiveInstance()).get();
        let mut objectArray: Vec<Option<Rc<RefCell<Box<dyn std::any::Any>>>>> = jcall!(HashtableUtil::getInstance()).getKeysAsArray(hashtable.clone());
        let mut basicArrayList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = None;
        let mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>> = None;
        let mut size: i32 = (objectArray.len() as i32).clone();
        for index in (0..size) {
            anyType = (objectArray[(index) as usize]).clone();
            basicArrayList = { let java_value = ({ let erased = (jcall!(hashtable).get(anyType.clone())).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::util::BasicArrayList::BasicArrayList>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>) }) }).clone(); java_value };
            self.updateExclusiveList(gameFeature.clone(), basicArrayList.clone());
        }
    }
    

    // throws Exception
    pub fn updateExclusiveList(&mut self, mut gameFeature: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>>, mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) {
        if jcall!(list).contains(crate::java::lang::JavaSelf::java_box_reference(gameFeature.clone())) {
            let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
            let mut addIndex: i32 = jcall!(list).indexOf(crate::java::lang::JavaSelf::java_box_reference(gameFeature.clone()));
            let mut size: i32 = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(list)) };
            for index in (0..size) {
                if addIndex != index {
                    jcall!(features).remove({ let erased = (jcall!(list).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::game::configuration::feature::Feature::Feature>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>) }) });
                } else {
                    jcall!(features).add({ let erased = (jcall!(list).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::game::configuration::feature::Feature::Feature>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>) }) });
                }
            }
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " GameFeatureUtil ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            tsUtil: None,
            enumerationUtil: None,
            ON_GAME_FEATURE_CHANGE: String::new(),
            GAME_FEATURE_CHANGED: String::new(),
        }
    }
}

