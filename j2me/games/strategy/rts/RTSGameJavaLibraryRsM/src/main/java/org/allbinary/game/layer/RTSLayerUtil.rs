// 
// AllBinary Open License Version 1 
// Copyright (c) 2003 AllBinary 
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
// package org.allbinary.game.layer
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::identification::GroupCommonFactory::GroupCommonFactory;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::direction::DirectionFactory::DirectionFactory;
use crate::org::allbinary::game::GameInfo::GameInfo;
use crate::org::allbinary::game::combat::weapon::WeaponProperties::WeaponProperties;
use crate::org::allbinary::game::identification::BasicGroupFactory::BasicGroupFactory;
use crate::org::allbinary::game::part::PartInterface::PartInterface;
use crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPart;
use crate::org::allbinary::logic::StdUtil::StdUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMap;
use crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMap;
use crate::org::allbinary::util::ABHashtable::ABHashtable;
use crate::java::lang::Exception::*;
use super::RTSLayer::RTSLayer;
use super::FakeLayerManager::FakeLayerManager;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct RTSLayerUtil {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub groupCommonFactory: Option<Rc<RefCell<GroupCommonFactory>>>,
    pub MAX_RELOAD_TIME: i64,
}

pub static RTSLayerUtil_instance: crate::JavaStatic<Option<Rc<RefCell<RTSLayerUtil>>>> = crate::JavaStatic::new(|| RTSLayerUtil::new());

impl RTSLayerUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            groupCommonFactory: None,
            MAX_RELOAD_TIME: 0_i64,
        };
        this.logUtil = LogUtil::getInstance();
        this.groupCommonFactory = GroupCommonFactory::getInstance();
        this.MAX_RELOAD_TIME = ((i32::MAX) as i64) / 100000_i64;
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(Rc::new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<RTSLayerUtil>>> {
        return RTSLayerUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn createWeaponProperties(&mut self, mut weaponProperties: Option<Rc<RefCell<WeaponProperties>>>, mut currentLevel: i32, mut lastLevel: i32) -> Option<Rc<RefCell<WeaponProperties>>> {
        let mut reloadTime: i64 = jcall!(weaponProperties).getReloadTime();
        if lastLevel > currentLevel {
            reloadTime = reloadTime + 50_i64;
        } else if lastLevel < currentLevel {
            reloadTime = reloadTime - 50_i64;
        }
        let mut newWeaponProperties: Option<Rc<RefCell<WeaponProperties>>> = WeaponProperties::new(reloadTime.clone(), { let java_argument = jcall!(weaponProperties).getTargetingTime(); java_argument }, { let java_argument = jcall!({ let receiver = jcall!(weaponProperties).getSpeed(); receiver }).getUnscaled(); java_argument }, { let java_argument = jcall!(weaponProperties).getDamage() / lastLevel * currentLevel; java_argument }, { let java_argument = jcall!(weaponProperties).getDissipation(); java_argument });
        return newWeaponProperties.clone();
    }
    

    pub fn downgrade(&mut self, mut rtsLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>>) {
        { let java_receiver = rtsLayer.clone(); let java_arguments = ({ let java_arguments = (); crate::org::allbinary::game::layer::RTSInterface::RTSInterface::getLevel(jcall!(rtsLayer)) } - 1,); jcall!(java_receiver).setLevel(java_arguments.0); };
        let mut partInterfaceArray: Vec<Option<Rc<RefCell<dyn PartInterface>>>> = jcall!(rtsLayer).getPartInterfaceArray();
        let mut size: i32 = (partInterfaceArray.len() as i32).clone();
        let mut partInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn>>> = None;
        {
            let mut index: i32 = size.clone();
            while { index -= 1; index } >= 0 {
            partInterface = (partInterfaceArray[(index) as usize]).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
            { let java_receiver = partInterface.clone(); let java_arguments = ({ let java_arguments = ({ let java_argument = jcall!(partInterface).getWeaponProperties(); java_argument }, { let java_argument = { let java_arguments = (); crate::org::allbinary::game::layer::RTSInterface::RTSInterface::getLevel(jcall!(rtsLayer)) }; java_argument }, { let java_arguments = (); crate::org::allbinary::game::layer::RTSInterface::RTSInterface::getLevel(jcall!(rtsLayer)) } + 1,); self.createWeaponProperties(java_arguments.0, java_arguments.1, java_arguments.2) },); jcall!(java_receiver).setWeaponProperties(java_arguments.0); };
            }
        }
        jcall!(rtsLayer).select();
    }
    

    pub fn upgrade(&mut self, mut rtsLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>>) {
        { let java_receiver = rtsLayer.clone(); let java_arguments = ({ let java_arguments = (); crate::org::allbinary::game::layer::RTSInterface::RTSInterface::getLevel(jcall!(rtsLayer)) } + 1,); jcall!(java_receiver).setLevel(java_arguments.0); };
        let mut partInterfaceArray: Vec<Option<Rc<RefCell<dyn PartInterface>>>> = jcall!(rtsLayer).getPartInterfaceArray();
        let mut size: i32 = (partInterfaceArray.len() as i32).clone();
        let mut partInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn>>> = None;
        {
            let mut index: i32 = size.clone();
            while { index -= 1; index } >= 0 {
            partInterface = (partInterfaceArray[(index) as usize]).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
            { let java_receiver = partInterface.clone(); let java_arguments = ({ let java_arguments = ({ let java_argument = jcall!(partInterface).getWeaponProperties(); java_argument }, { let java_argument = { let java_arguments = (); crate::org::allbinary::game::layer::RTSInterface::RTSInterface::getLevel(jcall!(rtsLayer)) }; java_argument }, { let java_arguments = (); crate::org::allbinary::game::layer::RTSInterface::RTSInterface::getLevel(jcall!(rtsLayer)) } - 1,); self.createWeaponProperties(java_arguments.0, java_arguments.1, java_arguments.2) },); jcall!(java_receiver).setWeaponProperties(java_arguments.0); };
            }
        }
        jcall!(rtsLayer).select();
    }
    

    pub fn getCostExponential(&mut self, mut cost: i64) -> i64 {
        return ((cost * cost * cost) / (cost * 1000_i64));
    }
    

    pub fn getWeaponPropertiesCost(&mut self, mut weaponProperties: Option<Rc<RefCell<WeaponProperties>>>) -> i32 {
        let mut cost: i64 = (({ let java_value = ((({ let java_value = jcall!(weaponProperties).getDamage(); java_value }) + jcall!(weaponProperties).getRange()) as i64); java_value }) + ((self.MAX_RELOAD_TIME / jcall!(weaponProperties).getReloadTime()) >> 1));
        cost = self.getCostExponential(cost.clone());
        return ((cost) as i32);
    }
    

    pub fn getCost(&mut self, mut rtsLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>>) -> i32 {
        let mut total: i32 = 0;
        let mut partInterfaceArray: Vec<Option<Rc<RefCell<dyn PartInterface>>>> = jcall!(rtsLayer).getPartInterfaceArray();
        let mut size: i32 = (partInterfaceArray.len() as i32).clone();
        let mut partInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn>>> = None;
        let mut weaponProperties: Option<Rc<RefCell<WeaponProperties>>> = None;
        for index in (0..=size - 1).rev() {
            partInterface = (partInterfaceArray[(index) as usize]).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
            weaponProperties = { let java_value = (jcall!(partInterface).getWeaponProperties()).clone(); java_value };
            total += self.getWeaponPropertiesCost(weaponProperties.clone());
        }
        return total.clone();
    }
    

    pub fn getDowngradeCost(&mut self, mut rtsLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>>) -> i32 {
        let mut partInterfaceArray: Vec<Option<Rc<RefCell<dyn PartInterface>>>> = jcall!(rtsLayer).getPartInterfaceArray();
        let mut size: i32 = (partInterfaceArray.len() as i32).clone();
        let mut downgradeCost: i32 = 0;
        let mut partInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn>>> = None;
        let mut weaponProperties: Option<Rc<RefCell<WeaponProperties>>> = None;
        let mut downgradeWeaponCost: i32 = 0;
        let mut currentWeaponCost: i32 = 0;
        for index in (0..=size - 1).rev() {
            partInterface = (partInterfaceArray[(index) as usize]).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
            weaponProperties = { let java_value = (jcall!(partInterface).getWeaponProperties()).clone(); java_value };
            downgradeWeaponCost = { let java_value = ({ let java_arguments = ({ let java_arguments = (weaponProperties.clone(), { let java_argument = { let java_arguments = (); crate::org::allbinary::game::layer::RTSInterface::RTSInterface::getLevel(jcall!(rtsLayer)) } - 1; java_argument }, { let java_argument = { let java_arguments = (); crate::org::allbinary::game::layer::RTSInterface::RTSInterface::getLevel(jcall!(rtsLayer)) }; java_argument },); self.createWeaponProperties(java_arguments.0, java_arguments.1, java_arguments.2) },); self.getWeaponPropertiesCost(java_arguments.0) }).clone(); java_value };
            currentWeaponCost = self.getWeaponPropertiesCost(weaponProperties.clone());
            downgradeCost += (currentWeaponCost - downgradeWeaponCost);
        }
        downgradeCost = downgradeCost * 9 / 10;
        { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(String::from("Total Cost: ")).appendint(downgradeCost.clone()).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("getDowngradeCost"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        return downgradeCost.clone();
    }
    

    pub fn getUpgradeCost(&mut self, mut rtsLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>>) -> i32 {
        let mut upgradeCost: i32 = 0;
        let mut partInterfaceArray: Vec<Option<Rc<RefCell<dyn PartInterface>>>> = jcall!(rtsLayer).getPartInterfaceArray();
        let mut size: i32 = (partInterfaceArray.len() as i32).clone();
        let mut partInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn>>> = None;
        let mut weaponProperties: Option<Rc<RefCell<WeaponProperties>>> = None;
        let mut upgradedWeaponCost: i32 = 0;
        let mut currentWeaponCost: i32 = 0;
        for index in (0..=size - 1).rev() {
            partInterface = (partInterfaceArray[(index) as usize]).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
            weaponProperties = { let java_value = (jcall!(partInterface).getWeaponProperties()).clone(); java_value };
            upgradedWeaponCost = { let java_value = ({ let java_arguments = ({ let java_arguments = (weaponProperties.clone(), { let java_argument = { let java_arguments = (); crate::org::allbinary::game::layer::RTSInterface::RTSInterface::getLevel(jcall!(rtsLayer)) } + 1; java_argument }, { let java_argument = { let java_arguments = (); crate::org::allbinary::game::layer::RTSInterface::RTSInterface::getLevel(jcall!(rtsLayer)) }; java_argument },); self.createWeaponProperties(java_arguments.0, java_arguments.1, java_arguments.2) },); self.getWeaponPropertiesCost(java_arguments.0) }).clone(); java_value };
            currentWeaponCost = self.getWeaponPropertiesCost(weaponProperties.clone());
            upgradeCost += (upgradedWeaponCost - currentWeaponCost);
        }
        { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(String::from("Total Cost: ")).appendint(upgradeCost.clone()).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("getUpgradeCost"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        return upgradeCost.clone();
    }
    

    // throws Exception
    pub fn destroyAndClear(&mut self, mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) {
        let mut rtsLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>> = None;
        for index in (0..={ let java_bound = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(list)) } - 1; java_bound }).rev() {
            rtsLayer = { let java_value = ({ let erased = ({ let java_arguments = (index.clone(),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::get(jcall!(list), java_arguments.0) }).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::game::layer::RTSLayer::RTSLayer>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>) }) }).clone(); java_value };
            jcall!(rtsLayer).setDestroyed(true);
        }
        { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::clear(jcall!(list)) };
    }
    

    pub fn createFakeRTSLayerHashtable(&mut self, mut baseRaceTrackGeographicMap: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn>>>) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> {
        let mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> = jcall!(StdUtil::getInstance()).createHashtable();
        let mut layerManager: Option<Rc<RefCell<FakeLayerManager>>> = FakeLayerManager::new(crate::org::allbinary::game::GameInfo::GameInfo_NONE.with(Clone::clone).clone());
        jcall!(layerManager).setGeographicMapInterface(vec![baseRaceTrackGeographicMap.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>)]);
        jcall!(hashtable).put(crate::java_into_object(crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManager_ID.with(Clone::clone).clone()), crate::java::lang::JavaSelf::java_box_reference(layerManager.clone()));
        { let java_receiver = hashtable.clone(); let java_arguments = ({ let java_argument = crate::java_into_object(({ let java_field = jcall!(DirectionFactory::getInstance()).NAME.clone(); java_field }).clone()); java_argument }, crate::java::lang::JavaSelf::java_box_reference(({ let java_field = jcall!(DirectionFactory::getInstance()).LEFT.clone(); java_field }).clone()),); jcall!(java_receiver).put(java_arguments.0, java_arguments.1); };
        { let java_receiver = hashtable.clone(); let java_arguments = (crate::java_into_object(({ let java_field = jcall!(self.groupCommonFactory).ID.clone(); java_field }).clone()), crate::java_into_object(({ let java_field = jcall!(BasicGroupFactory::getInstance()).NONE_ARRAY.clone(); java_field }).clone()),); jcall!(java_receiver).put(java_arguments.0, java_arguments.1); };
        return hashtable.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " RTSLayerUtil ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            groupCommonFactory: None,
            MAX_RELOAD_TIME: 0_i64,
        }
    }
}

