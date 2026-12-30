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
// package org.allbinary.game.input
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::input::analog::AnalogLocationInputFactory::AnalogLocationInputFactory;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct LocalPlayerInputIdFactory {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub MAX_NUMBER_OF_PLAYERS: i32,
    pub MAX_FAST_DEVICEID: i32,
    pub deviceIdToplayerId: Vec<i32>,
    pub playerIdToDeviceId: Vec<i32>,
    pub playersInPlay: Vec<bool>,
    pub totalDevicesMapped: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of LocalPlayerInputIdFactory
impl crate::java::lang::JavaCycles::JavaTrace for LocalPlayerInputIdFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
    }
}

pub static LocalPlayerInputIdFactory_instance: crate::JavaStatic<Option<Rc<RefCell<LocalPlayerInputIdFactory>>>> = crate::JavaStatic::new(|| LocalPlayerInputIdFactory::new());

impl LocalPlayerInputIdFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            MAX_NUMBER_OF_PLAYERS: 0,
            MAX_FAST_DEVICEID: 0,
            deviceIdToplayerId: Vec::new(),
            playerIdToDeviceId: Vec::new(),
            playersInPlay: Vec::new(),
            totalDevicesMapped: 0,
        };
        this.logUtil = LogUtil::getInstance();
        this.MAX_NUMBER_OF_PLAYERS = 6;
        this.MAX_FAST_DEVICEID = 65;
        this.deviceIdToplayerId = vec![0; (this.MAX_FAST_DEVICEID) as usize];
        this.playerIdToDeviceId = vec![0; (this.MAX_NUMBER_OF_PLAYERS) as usize];
        this.playersInPlay = vec![false; (this.MAX_NUMBER_OF_PLAYERS) as usize];
        this.totalDevicesMapped = 0;
        for index in (0..=(this.deviceIdToplayerId.len() as i32) - 1).rev() {
            { let java_index = (index) as usize; this.deviceIdToplayerId[java_index] = -1; };
        }
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<LocalPlayerInputIdFactory>>> {
        return LocalPlayerInputIdFactory_instance.with(Clone::clone).clone();
    }
    

    pub fn getDeviceId(&mut self, mut playerInputId: i32) -> i32 {
        return self.playerIdToDeviceId[(playerInputId) as usize].clone();
    }
    

    pub fn getPlayerForDevice(&mut self, mut deviceId: i32) -> i32 {
        let mut index: i32 = 0;
        if deviceId < self.MAX_FAST_DEVICEID {
            let mut playerInputId: i32 = self.deviceIdToplayerId[(deviceId) as usize].clone();
            if playerInputId != -1 {
                return playerInputId.clone();
            }
        } else {
            for index in (0..=self.totalDevicesMapped - 1).rev() {
                if self.playerIdToDeviceId[(index) as usize] == deviceId {
                    return index.clone();
                }
            }
        }
        index = self.totalDevicesMapped.clone();
        if deviceId < self.MAX_FAST_DEVICEID {
            { let java_index = (deviceId) as usize; self.deviceIdToplayerId[java_index] = index.clone(); };
        } else {
            { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(StringMaker::new()).append(String::from("Added DeviceId: ")).appendint(deviceId.clone()).append(String::from(" beyond fast Id list")).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("getPlayerForDevice"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        }
        { let java_index = (index) as usize; self.playerIdToDeviceId[java_index] = deviceId.clone(); };
        jcall!(AnalogLocationInputFactory::getInstance()).addPlayer(self.totalDevicesMapped.clone());
        self.totalDevicesMapped += 1;
        { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(StringMaker::new()).append(String::from("Added DeviceId: ")).appendint(deviceId.clone()).append(String::from(" at: ")).appendint(index.clone()).append(String::from(" Total: ")).appendint(self.totalDevicesMapped.clone()).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("getPlayerForDevice"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        return index.clone();
    }
    

    pub fn getTotalDevicesInPlay(&mut self) -> i32 {
        let mut total: i32 = 0;
        for index in (0..=self.totalDevicesMapped - 1).rev() {
            if self.playersInPlay[(index) as usize] == true {
                total += 1;
            }
        }
        return total.clone();
    }
    

    pub fn isPlayerInPlay(&mut self, mut playerInputId: i32) -> bool {
        return self.playersInPlay[(playerInputId) as usize].clone();
    }
    

    pub fn setPlayerInPlay(&mut self, mut playerInputId: i32) {
        { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(StringMaker::new()).append(String::from("Setting PlayerInPlay with playerInputId: ")).appendint(playerInputId.clone()).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("setPlayerInPlay"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        { let java_index = (playerInputId) as usize; self.playersInPlay[java_index] = true; };
    }
    

    pub fn setPlayerOutOfPlay(&mut self, mut playerInputId: i32) {
        { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(StringMaker::new()).append(String::from("Setting PlayerOutOfPlay with playerInputId: ")).appendint(playerInputId.clone()).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("setPlayerOutOfPlay"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        { let java_index = (playerInputId) as usize; self.playersInPlay[java_index] = false; };
    }
    

    pub fn getPlayersInPlay(&mut self) -> Vec<bool> {
        return self.playersInPlay.clone();
    }
}

