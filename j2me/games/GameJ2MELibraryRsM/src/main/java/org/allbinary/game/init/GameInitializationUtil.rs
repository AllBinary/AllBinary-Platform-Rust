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
// package org.allbinary.game.init
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::configuration::event::ChangedGameFeatureListener::ChangedGameFeatureListener;
use crate::org::allbinary::game::configuration::event::GameInitializedEvent::GameInitializedEvent;
use crate::org::allbinary::game::configuration::event::GameInitializedEventHandler::GameInitializedEventHandler;
use crate::org::allbinary::game::configuration::feature::Features::Features;
use crate::org::allbinary::game::configuration::feature::MainFeatureFactory::MainFeatureFactory;
use crate::org::allbinary::game::resource::ResourceLoadingLevelFactory::ResourceLoadingLevelFactory;
use crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas;
use crate::org::allbinary::logic::system::security::licensing::AbeClientInformationInterface::AbeClientInformationInterface;
use crate::javax::microedition::lcdui::CommandListener::CommandListener;
use crate::java::lang::Exception::*;
use super::GameInitializationInterface::GameInitializationInterface;
use super::BasicBuildGameInitializerFactory::BasicBuildGameInitializerFactory;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct GameInitializationUtil {
    pub EVENT: Option<Rc<RefCell<GameInitializedEvent>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of GameInitializationUtil
impl crate::java::lang::JavaCycles::JavaTrace for GameInitializationUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.EVENT, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.EVENT);
    }
}

pub static GameInitializationUtil_instance: crate::JavaStatic<Option<Rc<RefCell<GameInitializationUtil>>>> = crate::JavaStatic::new(|| GameInitializationUtil::new());

impl GameInitializationUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct();
        java_value
    }

    // The Java default constructor on the object (base default constructor and field initializers)
    pub fn init_struct(&mut self) {
        let this: &mut Self = self;
        this.EVENT = GameInitializedEvent::new(crate::java_into_object(crate::java::lang::JavaSelf::java_self::<crate::org::allbinary::game::init::GameInitializationUtil::GameInitializationUtil>(crate::java::lang::JavaSelf::java_self_address(&*this))));
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct();
        this
    }
    

    // throws Exception
    pub fn initDemo(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>, mut canvas: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>>, mut gameInitializationInterfaceFactoryInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::init::BasicBuildGameInitializerFactory::BasicBuildGameInitializerFactoryDyn>>>) {
        let mut mainFeatureFactory: Option<Rc<RefCell<MainFeatureFactory>>> = MainFeatureFactory::getInstance();
        if jcall!(ChangedGameFeatureListener::getInstance()).isChangedFeature(({ let java_field = jcall!(mainFeatureFactory).STATIC.clone(); java_field }).clone()) {
            let mut gameInitializationInterface: Option<Rc<RefCell<dyn GameInitializationInterface>>> = crate::org::allbinary::game::init::GameInitializationInterfaceFactoryInterface::GameInitializationInterfaceFactoryInterface::getInstance(&mut *jcall!(gameInitializationInterfaceFactoryInterface));
            let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
            if jcall!(features).isFeature(({ let java_field = jcall!(mainFeatureFactory).LOAD_ALL.clone(); java_field }).clone()) {
                self.initGame(abeClientInformation.clone(), canvas.clone(), gameInitializationInterfaceFactoryInterface.clone());
            } else if jcall!(features).isFeature(({ let java_field = jcall!(mainFeatureFactory).LOAD_ONDEMAND.clone(); java_field }).clone()) {
                let mut resourceLoadingLevelFactory: Option<Rc<RefCell<ResourceLoadingLevelFactory>>> = ResourceLoadingLevelFactory::getInstance();
                jcall!(gameInitializationInterface).init(abeClientInformation.clone(), { let java_argument = jcall!(canvas).getCustomCommandListener(); java_argument }, { let java_argument = jcall!(({ let java_field = jcall!(resourceLoadingLevelFactory).LOAD_EARLY.clone(); java_field })).getLevel(); java_argument });
                jcall!(self.EVENT).setResourceLoadingLevel(({ let java_field = jcall!(resourceLoadingLevelFactory).LOAD_EARLY.clone(); java_field }).clone());
            } else {
                panic!("{:?}", format!("{}: {:?}", "Exception", (String::from("No Loading Feature Available"))));
            }
            jcall!(GameInitializedEventHandler::getInstance()).fireEvent(self.EVENT.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>));
        }
    }
    

    // throws Exception
    pub fn initGame(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>, mut canvas: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>>, mut gameInitializationInterfaceFactoryInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::init::BasicBuildGameInitializerFactory::BasicBuildGameInitializerFactoryDyn>>>) {
        if jcall!(ChangedGameFeatureListener::getInstance()).isChangedFeature(({ let java_field = jcall!(MainFeatureFactory::getInstance()).STATIC.clone(); java_field }).clone()) {
            let mut gameInitializationInterface: Option<Rc<RefCell<dyn GameInitializationInterface>>> = crate::org::allbinary::game::init::GameInitializationInterfaceFactoryInterface::GameInitializationInterfaceFactoryInterface::getInstance(&mut *jcall!(gameInitializationInterfaceFactoryInterface));
            let mut resourceLoadingLevelFactory: Option<Rc<RefCell<ResourceLoadingLevelFactory>>> = ResourceLoadingLevelFactory::getInstance();
            jcall!(gameInitializationInterface).init(abeClientInformation.clone(), { let java_argument = jcall!(canvas).getCustomCommandListener(); java_argument }, { let java_argument = jcall!(({ let java_field = jcall!(resourceLoadingLevelFactory).LOAD_ALL.clone(); java_field })).getLevel(); java_argument });
            jcall!(self.EVENT).setResourceLoadingLevel(({ let java_field = jcall!(resourceLoadingLevelFactory).LOAD_ALL.clone(); java_field }).clone());
            jcall!(GameInitializedEventHandler::getInstance()).fireEvent(self.EVENT.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>));
            jcall!(ChangedGameFeatureListener::getInstance()).remove(({ let java_field = jcall!(MainFeatureFactory::getInstance()).STATIC.clone(); java_field }).clone());
        }
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<GameInitializationUtil>>> {
        return GameInitializationUtil_instance.with(Clone::clone).clone();
    }
    

    // throws Exception
    pub fn initGameWithListener(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>, mut listener: Option<Rc<RefCell<dyn CommandListener>>>, mut gameInitializationInterfaceFactoryInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::init::BasicBuildGameInitializerFactory::BasicBuildGameInitializerFactoryDyn>>>) {
        if jcall!(ChangedGameFeatureListener::getInstance()).isChangedFeature(({ let java_field = jcall!(MainFeatureFactory::getInstance()).STATIC.clone(); java_field }).clone()) {
            let mut gameInitializationInterface: Option<Rc<RefCell<dyn GameInitializationInterface>>> = crate::org::allbinary::game::init::GameInitializationInterfaceFactoryInterface::GameInitializationInterfaceFactoryInterface::getInstance(&mut *jcall!(gameInitializationInterfaceFactoryInterface));
            let mut resourceLoadingLevelFactory: Option<Rc<RefCell<ResourceLoadingLevelFactory>>> = ResourceLoadingLevelFactory::getInstance();
            jcall!(gameInitializationInterface).init(abeClientInformation.clone(), listener.clone(), { let java_argument = jcall!(({ let java_field = jcall!(resourceLoadingLevelFactory).LOAD_ALL.clone(); java_field })).getLevel(); java_argument });
            jcall!(self.EVENT).setResourceLoadingLevel(({ let java_field = jcall!(resourceLoadingLevelFactory).LOAD_ALL.clone(); java_field }).clone());
            jcall!(GameInitializedEventHandler::getInstance()).fireEvent(self.EVENT.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>));
            jcall!(ChangedGameFeatureListener::getInstance()).remove(({ let java_field = jcall!(MainFeatureFactory::getInstance()).STATIC.clone(); java_field }).clone());
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " GameInitializationUtil ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            EVENT: None,
        }
    }
}

