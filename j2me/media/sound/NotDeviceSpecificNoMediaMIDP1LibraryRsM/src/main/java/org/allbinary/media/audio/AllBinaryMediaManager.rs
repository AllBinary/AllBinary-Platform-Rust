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
// package org.allbinary.media.audio
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::java::io::InputStream::InputStream;
use crate::javax::microedition::media::Player::Player;
use crate::org::allbinary::TsUtil::TsUtil;
use crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvasFactory::ProgressCanvasFactory;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;
use super::Sounds::Sounds;
use super::SoundsFactoryInterface::SoundsFactoryInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

//NotDeviceSpecificNoMediaMIDP1Library
pub struct AllBinaryMediaManager {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of AllBinaryMediaManager
impl crate::java::lang::JavaCycles::JavaTrace for AllBinaryMediaManager {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static AllBinaryMediaManager_THIS: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("AllBinaryMediaManagerNoMediaMIDP1"));

impl AllBinaryMediaManager {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn isMuted() -> bool {
        return false;
    }
    

    pub fn setMuted(mut aMuted: bool) {
    }
    

    pub fn update() -> bool {
        return true;
    }
    

    // throws Exception
    pub fn init(mut soundsFactoryInterface: Option<Rc<RefCell<dyn SoundsFactoryInterface>>>) {
        let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
        let mut commonString: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
        jcall!(logUtil).putF(({ let java_field = jcall!(commonString).START.clone(); java_field }).clone(), crate::java_into_object(AllBinaryMediaManager_THIS.with(Clone::clone).clone()), ({ let java_field = jcall!(commonString).INIT.clone(); java_field }).clone());
        jcall!(ProgressCanvasFactory::getInstance()).addNormalPortion(50, String::from("Media Manager"));
        jcall!(Sounds::new(soundsFactoryInterface.clone())).init();
    }
    

    // throws Exception
    pub fn shutdown(mut soundsFactoryInterface: Option<Rc<RefCell<dyn SoundsFactoryInterface>>>) {
        jcall!(Sounds::new(soundsFactoryInterface.clone())).stopAll();
        jcall!(Sounds::new(soundsFactoryInterface.clone())).closeAll();
        jcall!(TsUtil::getInstance()).gc();
    }
    

    pub fn createPlayerFromInputStream(mut stream: Option<Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>>, mut r#type: String) -> Option<Rc<RefCell<dyn Player>>> {
        let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
        let mut commonString: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
        jcall!(logUtil).putF(({ let java_field = jcall!(commonString).START.clone(); java_field }).clone(), crate::java_into_object(AllBinaryMediaManager_THIS.with(Clone::clone).clone()), String::from("creatPlayer(InputStream)"));
        return (crate::org::allbinary::media::audio::NoPlayer::NoPlayer_NO_PLAYER.with(Clone::clone)).clone().map(|reference| reference as Rc<RefCell<dyn Player>>);
    }
    

    pub fn createPlayer(mut locator: String) -> Option<Rc<RefCell<dyn Player>>> {
        let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
        let mut commonString: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
        jcall!(logUtil).putF(({ let java_field = jcall!(commonString).START.clone(); java_field }).clone(), crate::java_into_object(AllBinaryMediaManager_THIS.with(Clone::clone).clone()), String::from("creatPlayer(locator)"));
        return (crate::org::allbinary::media::audio::NoPlayer::NoPlayer_NO_PLAYER.with(Clone::clone)).clone().map(|reference| reference as Rc<RefCell<dyn Player>>);
    }
    

    // synchronized
    pub fn playTone(mut frequency: i32, mut time: i32, mut volume: i32) {
    }
    

    pub fn getSupportedContentTypes(mut protocol: String) -> Vec<String> {
        return jcall!(StringUtil::getInstance()).getArrayInstance();
    }
    

    pub fn getSupportedProtocols(mut content_type: String) -> Vec<String> {
        return jcall!(StringUtil::getInstance()).getArrayInstance();
    }
}

