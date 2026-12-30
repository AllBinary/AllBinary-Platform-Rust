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
use crate::javax::microedition::lcdui::ItemStateListener::ItemStateListener;
use crate::org::allbinary::game::configuration::GameConfigurationGauge::GameConfigurationGauge;
use crate::org::allbinary::game::configuration::GameConfigurationUtil::GameConfigurationUtil;
use crate::org::allbinary::game::configuration::GameOptionsForm::GameOptionsForm;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::string::CommonLabels::CommonLabels;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use crate::java::lang::Exception::*;
use super::GameFeatureFactory::GameFeatureFactory;
use super::GameFeature::GameFeature;
use super::GameFeatureUtil::GameFeatureUtil;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct GameFeatureItemStateListener {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub gameOptionsForm: Option<Rc<RefCell<GameOptionsForm>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of GameFeatureItemStateListener
impl crate::java::lang::JavaCycles::JavaTrace for GameFeatureItemStateListener {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameOptionsForm, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameOptionsForm);
    }
}

pub static mut GameFeatureItemStateListener_toggleList: std::cell::LazyCell<Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>> = std::cell::LazyCell::new(|| BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>));
impl ItemStateListener for GameFeatureItemStateListener {
    fn itemStateChanged(&mut self, mut item: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Item::ItemDyn>>>) { Self::itemStateChanged(self, item) }
}

impl GameFeatureItemStateListener {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut gameOptionsForm: Option<Rc<RefCell<GameOptionsForm>>>) -> Self {
        let mut this = Self {
            logUtil: None,
            gameOptionsForm: None,
        };
        this.logUtil = LogUtil::getInstance();
        this.gameOptionsForm = gameOptionsForm.clone();
        let mut gameFeatureFactory: Option<Rc<RefCell<GameFeatureFactory>>> = GameFeatureFactory::getInstance();
        GameFeatureItemStateListener::add(({ let java_field = jcall!(gameFeatureFactory).ARTIFICIAL_INTELLEGENCE_PROCESSOR.clone(); java_field }).clone());
        GameFeatureItemStateListener::add(({ let java_field = jcall!(gameFeatureFactory).COLLIDABLE_INTERFACE_LAYER_PROCESSOR.clone(); java_field }).clone());
        GameFeatureItemStateListener::add(({ let java_field = jcall!(gameFeatureFactory).DAMAGE_FLOATERS.clone(); java_field }).clone());
        GameFeatureItemStateListener::add(({ let java_field = jcall!(gameFeatureFactory).DROPPED_ITEMS.clone(); java_field }).clone());
        GameFeatureItemStateListener::add(({ let java_field = jcall!(gameFeatureFactory).GAME_INPUT_LAYER_PROCESSOR.clone(); java_field }).clone());
        GameFeatureItemStateListener::add(({ let java_field = jcall!(gameFeatureFactory).HEALTH_BARS.clone(); java_field }).clone());
        GameFeatureItemStateListener::add(({ let java_field = jcall!(gameFeatureFactory).SOUND.clone(); java_field }).clone());
        GameFeatureItemStateListener::add(({ let java_field = jcall!(gameFeatureFactory).TICKABLE_LAYER_PROCESSOR.clone(); java_field }).clone());
        this
    }

    pub fn new(mut gameOptionsForm: Option<Rc<RefCell<GameOptionsForm>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(gameOptionsForm)))))
    }
    

    pub fn add(mut gameFeature: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::GameFeature::GameFeatureDyn>>>) {
        if !jcall!(unsafe { GameFeatureItemStateListener_toggleList.clone() }).contains(crate::java::lang::JavaSelf::java_box_reference(gameFeature.clone())) {
            jcall!(unsafe { GameFeatureItemStateListener_toggleList.clone() }).add(crate::java::lang::JavaSelf::java_box_reference(gameFeature.clone()));
        }
    }
    

    pub fn itemStateChanged(&mut self, mut item: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Item::ItemDyn>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut itemLabel: String = jcall!(item).getLabel();
            { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(({ let java_field = jcall!(CommonLabels::getInstance()).ITEM_LABEL.clone(); java_field }).clone()).append(itemLabel.clone()).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("itemStateChanged"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
            if crate::java::lang::JavaSelf::java_interface_cast::<crate::org::allbinary::game::configuration::GameConfigurationGauge::GameConfigurationGauge, _>(&(item)).is_some() {
                jcall!(GameConfigurationUtil::getInstance()).change(self.gameOptionsForm.clone(), (item).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<GameConfigurationGauge>() }, "ClassCastException: not a GameConfigurationGauge"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<GameConfigurationGauge>) } }));
            } else if crate::java::lang::JavaSelf::java_interface_cast::<dyn crate::javax::microedition::lcdui::ChoiceGroup::ChoiceGroupDyn, _>(&(item)).is_some() {
                let mut gameFeatureUtil: Option<Rc<RefCell<GameFeatureUtil>>> = GameFeatureUtil::getInstance();
                if jcall!(gameFeatureUtil).isExclusive(itemLabel.clone()) {
                    jcall!(gameFeatureUtil).updateExclusiveForChoiceGroup((item).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::javax::microedition::lcdui::ChoiceGroup::ChoiceGroupDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class")));
                } else {
                    jcall!(gameFeatureUtil).updateMultiple((item).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::javax::microedition::lcdui::ChoiceGroup::ChoiceGroupDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class")));
                }
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
            jcall!(self.logUtil).put(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("itemStateChanged"), crate::java_into_object(e.clone()));
            }
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn ItemStateListener>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn ItemStateListener>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " GameFeatureItemStateListener ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            gameOptionsForm: None,
        }
    }
}

