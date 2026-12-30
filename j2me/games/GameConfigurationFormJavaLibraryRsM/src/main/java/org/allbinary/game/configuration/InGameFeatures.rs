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
use crate::org::allbinary::game::configuration::feature::Features::Features;
use crate::org::allbinary::game::configuration::feature::GameFeatureChoiceGroups::GameFeatureChoiceGroups;
use crate::org::allbinary::game::configuration::feature::InGameFeatureChoiceGroups::InGameFeatureChoiceGroups;
use crate::org::allbinary::game::configuration::feature::SensorFeatureFactory::SensorFeatureFactory;
use crate::org::allbinary::game::configuration::feature::TouchFeatureFactory::TouchFeatureFactory;
use crate::org::allbinary::init::Init::Init;
use crate::org::allbinary::input::gyro::OrientationData::OrientationData;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct InGameFeatures {
    pub base: Init,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of InGameFeatures
impl crate::java::lang::JavaCycles::JavaTrace for InGameFeatures {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}


impl InGameFeatures {

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: Init::new_struct(),
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn init(&mut self) {
        let mut LABEL: String = String::from("Screen Buttons");
        let mut orientationData: Option<Rc<RefCell<OrientationData>>> = OrientationData::getInstance();
        let mut exclusiveOrientationSensorVector: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = { let erased = (jcall!({ let receiver = jcall!(GameFeatureChoiceGroups::getExclusiveInstance()).get(); receiver }).get(crate::java_into_object(crate::java_into_object((({ let java_field = jcall!(orientationData).ORIENTATION_SENSOR_INPUT.clone(); java_field })).clone())))).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::util::BasicArrayList::BasicArrayList>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>) }) };
        let mut inGameFeatureChoiceGroups: Option<Rc<RefCell<InGameFeatureChoiceGroups>>> = InGameFeatureChoiceGroups::getExclusiveInstance();
        if !crate::java::lang::JavaSelf::java_is_null(&(exclusiveOrientationSensorVector)) {
            let mut inGameExclusiveOrientationSensorVectorCanBeNull: Option<Rc<RefCell<Box<dyn std::any::Any>>>> = jcall!({ let receiver = jcall!(inGameFeatureChoiceGroups).get(); receiver }).get(crate::java_into_object(crate::java_into_object((({ let java_field = jcall!(orientationData).ORIENTATION_SENSOR_INPUT.clone(); java_field })).clone())));
            if crate::java::lang::JavaSelf::java_is_null(&(inGameExclusiveOrientationSensorVectorCanBeNull)) {
                self.addToInGameMenu();
            } else {
                let mut inGameExclusiveOrientationSensorVector: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = { let erased = (inGameExclusiveOrientationSensorVectorCanBeNull).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::util::BasicArrayList::BasicArrayList>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>) }) };
                if { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(inGameExclusiveOrientationSensorVector)) } == 0 {
                    self.addToInGameMenu();
                }
            }
        }
        let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
        if ({ let java_value = ({ let java_value = { let java_receiver = features.clone(); let java_arguments = (({ let java_field = jcall!(TouchFeatureFactory::getInstance()).SHOW_SCREEN_BUTTONS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>),); let java_result = jcall!(java_receiver).isFeature(java_arguments.0); java_result }; java_value }) || { let java_receiver = features.clone(); let java_arguments = (({ let java_field = jcall!(TouchFeatureFactory::getInstance()).AUTO_HIDE_SHOW_SCREEN_BUTTONS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>),); let java_result = jcall!(java_receiver).isFeature(java_arguments.0); java_result }; java_value }) || { let java_receiver = features.clone(); let java_arguments = (({ let java_field = jcall!(TouchFeatureFactory::getInstance()).HIDE_SCREEN_BUTTONS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>),); let java_result = jcall!(java_receiver).isFeature(java_arguments.0); java_result } {
            let mut exclusiveScreenButtonsVector: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
            let mut touchFeatureFactory: Option<Rc<RefCell<TouchFeatureFactory>>> = TouchFeatureFactory::getInstance();
            { let java_arguments = (crate::java::lang::JavaSelf::java_box_reference(({ let java_field = jcall!(touchFeatureFactory).AUTO_HIDE_SHOW_SCREEN_BUTTONS.clone(); java_field }).clone()),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::add(jcall!(exclusiveScreenButtonsVector), java_arguments.0) };
            { let java_arguments = (crate::java::lang::JavaSelf::java_box_reference(({ let java_field = jcall!(touchFeatureFactory).SHOW_SCREEN_BUTTONS.clone(); java_field }).clone()),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::add(jcall!(exclusiveScreenButtonsVector), java_arguments.0) };
            { let java_arguments = (crate::java::lang::JavaSelf::java_box_reference(({ let java_field = jcall!(touchFeatureFactory).HIDE_SCREEN_BUTTONS.clone(); java_field }).clone()),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::add(jcall!(exclusiveScreenButtonsVector), java_arguments.0) };
            jcall!(inGameFeatureChoiceGroups).add(LABEL.clone(), exclusiveScreenButtonsVector.clone());
        }
    }
    

    pub fn addToInGameMenu(&mut self) {
        let mut orientationData: Option<Rc<RefCell<OrientationData>>> = OrientationData::getInstance();
        let mut inGameExclusiveOrientationSensorVector: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        { let java_arguments = (crate::java::lang::JavaSelf::java_box_reference(({ let java_field = jcall!(SensorFeatureFactory::getInstance()).ORIENTATION_SENSORS.clone(); java_field }).clone()),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::add(jcall!(inGameExclusiveOrientationSensorVector), java_arguments.0) };
        { let java_arguments = (crate::java::lang::JavaSelf::java_box_reference(({ let java_field = jcall!(SensorFeatureFactory::getInstance()).NO_ORIENTATION.clone(); java_field }).clone()),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::add(jcall!(inGameExclusiveOrientationSensorVector), java_arguments.0) };
        jcall!(InGameFeatureChoiceGroups::getExclusiveInstance()).add(({ let java_field = jcall!(orientationData).ORIENTATION_SENSOR_INPUT.clone(); java_field }).clone(), inGameExclusiveOrientationSensorVector.clone());
    }
    

    pub fn isAny(&mut self) -> bool {
        let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
        let mut touchFeatureFactory: Option<Rc<RefCell<TouchFeatureFactory>>> = TouchFeatureFactory::getInstance();
        if ({ let java_value = ({ let java_value = jcall!(features).isFeature(({ let java_field = jcall!(touchFeatureFactory).SHOW_SCREEN_BUTTONS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)); java_value }) || jcall!(features).isFeature(({ let java_field = jcall!(touchFeatureFactory).AUTO_HIDE_SHOW_SCREEN_BUTTONS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)); java_value }) || jcall!(features).isFeature(({ let java_field = jcall!(touchFeatureFactory).HIDE_SCREEN_BUTTONS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) {
            return true;
        }
        let mut exclusiveOrientationSensorVector: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = { let erased = (jcall!({ let receiver = jcall!(GameFeatureChoiceGroups::getExclusiveInstance()).get(); receiver }).get(crate::java_into_object(crate::java_into_object((({ let java_field = jcall!(OrientationData::getInstance()).ORIENTATION_SENSOR_INPUT.clone(); java_field })).clone())))).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::util::BasicArrayList::BasicArrayList>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>) }) };
        if !crate::java::lang::JavaSelf::java_is_null(&(exclusiveOrientationSensorVector)) {
            return true;
        }
        return false;
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::init::InitInterface::InitInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::init::InitInterface::InitInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " InGameFeatures Init ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::init::Init::InitDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::init::Init::InitDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " InGameFeatures Init ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::init::Init::InitDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::init::Init::InitDyn>>));
        }
        this
    }
}
impl std::ops::Deref for InGameFeatures {
    type Target = Init;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for InGameFeatures {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::init::Init::InitDyn for InGameFeatures {
    fn as_Init(&self) -> &crate::org::allbinary::init::Init::Init { &self.base }
    fn as_Init_mut(&mut self) -> &mut crate::org::allbinary::init::Init::Init { &mut self.base }
}
impl crate::org::allbinary::init::InitInterface::InitInterface for InGameFeatures {
    fn init(&mut self) { Self::init(self) }
}


