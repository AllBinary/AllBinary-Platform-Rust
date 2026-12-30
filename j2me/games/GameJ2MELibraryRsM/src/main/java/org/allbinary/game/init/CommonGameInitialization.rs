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
use crate::javax::microedition::lcdui::CommandListener::CommandListener;
use crate::org::allbinary::game::resource::ResourceInitialization::ResourceInitialization;
use crate::org::allbinary::game::resource::ResourceLoadingLevelFactory::ResourceLoadingLevelFactory;
use crate::org::allbinary::graphics::PointFactory::PointFactory;
use crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvas;
use crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvasFactory::ProgressCanvasFactory;
use crate::org::allbinary::logic::math::SmallIntegerSingletonFactory::SmallIntegerSingletonFactory;
use crate::org::allbinary::logic::system::security::licensing::AbeClientInformationInterface::AbeClientInformationInterface;
use crate::org::allbinary::math::AngleFactory::AngleFactory;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;
use super::BaseGameInitialization::BaseGameInitialization;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct CommonGameInitialization {
    pub base: BaseGameInitialization,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of CommonGameInitialization
impl crate::java::lang::JavaCycles::JavaTrace for CommonGameInitialization {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
    }
}


impl CommonGameInitialization {
    

    pub fn new_struct(mut resourceInitializationArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::resource::ResourceInitialization::ResourceInitializationDyn>>>>, mut portion: i32) -> Self {
        let mut this = Self {
            base: BaseGameInitialization::new_struct(resourceInitializationArray.clone(), portion.clone()),
            commonStrings: None,
        };
        this.commonStrings = CommonStrings::getInstance();
        // super(...) is in the struct literal above
        this
    }

    pub fn new(mut resourceInitializationArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::resource::ResourceInitialization::ResourceInitializationDyn>>>>, mut portion: i32) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(resourceInitializationArray, portion)))))
    }
    

    // throws Exception
    pub fn init(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>, mut commandListener: Option<Rc<RefCell<dyn CommandListener>>>, mut level: i32) {
        { let java_arguments = (abeClientInformation.clone(), commandListener.clone(), level.clone(),); self.base.init(java_arguments.0, java_arguments.1, java_arguments.2) };
        let mut resourceLoadingLevelFactory: Option<Rc<RefCell<ResourceLoadingLevelFactory>>> = ResourceLoadingLevelFactory::getInstance();
        if ({ let java_value = !self.isGameInitialized(); java_value }) && level == jcall!(({ let java_field = jcall!(resourceLoadingLevelFactory).LOAD_ALL.clone(); java_field })).getLevel() {
            self.setGameInitialized(true);
            let mut progressCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>>> = ProgressCanvasFactory::getInstance();
            jcall!(SmallIntegerSingletonFactory::getInstance()).init();
            jcall!(progressCanvas).addNormalPortion(50, String::from("Integers"));
            jcall!(PointFactory::getInstance()).init();
            jcall!(progressCanvas).addNormalPortion(50, String::from("Points"));
            AngleFactory::getInstance();
            jcall!(progressCanvas).addNormalPortion(50, String::from("Angles"));
            CommonGameInitializationDyn::initGame(crate::java::lang::JavaSelf::java_self_dyn::<dyn CommonGameInitializationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self));
            crate::org::allbinary::init::InitInterface::InitInterface::init(&mut *jcall!(self.resourceInitializationArray[(self.GAME_RESOURCES) as usize]));
        }
        { let java_arguments = (level.clone(),); self.base.resourceInitialization(java_arguments.0) };
    }
    

    // throws Exception
    pub fn initGame(&mut self) {
        panic!("{:?}", format!("{}: {:?}", "Exception", (({ let java_field = jcall!(self.commonStrings).NOT_IMPLEMENTED.clone(); java_field }).clone())));
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::init::GameInitializationInterface::GameInitializationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::init::GameInitializationInterface::GameInitializationInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " CommonGameInitialization BaseGameInitialization ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::init::CommonGameInitialization::CommonGameInitializationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::init::CommonGameInitialization::CommonGameInitializationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::init::BaseGameInitialization::BaseGameInitializationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::init::BaseGameInitialization::BaseGameInitializationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " CommonGameInitialization BaseGameInitialization ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::init::BaseGameInitialization::BaseGameInitializationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::init::BaseGameInitialization::BaseGameInitializationDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: BaseGameInitialization::default_struct(),
            commonStrings: None,
        }
    }
}
impl std::ops::Deref for CommonGameInitialization {
    type Target = BaseGameInitialization;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for CommonGameInitialization {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait CommonGameInitializationDyn: crate::org::allbinary::game::init::BaseGameInitialization::BaseGameInitializationDyn {
    fn as_CommonGameInitialization(&self) -> &CommonGameInitialization;
    fn as_CommonGameInitialization_mut(&mut self) -> &mut CommonGameInitialization;
    fn initGame(&mut self) { CommonGameInitialization::initGame(self.as_CommonGameInitialization_mut()) }
}
impl CommonGameInitializationDyn for CommonGameInitialization {
    fn as_CommonGameInitialization(&self) -> &CommonGameInitialization { self }
    fn as_CommonGameInitialization_mut(&mut self) -> &mut CommonGameInitialization { self }
}

impl crate::org::allbinary::game::init::BaseGameInitialization::BaseGameInitializationDyn for CommonGameInitialization {
    fn as_BaseGameInitialization(&self) -> &crate::org::allbinary::game::init::BaseGameInitialization::BaseGameInitialization { &self.base }
    fn as_BaseGameInitialization_mut(&mut self) -> &mut crate::org::allbinary::game::init::BaseGameInitialization::BaseGameInitialization { &mut self.base }
}
impl crate::org::allbinary::game::init::GameInitializationInterface::GameInitializationInterface for CommonGameInitialization {
    fn init(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>, mut commandListener: Option<Rc<RefCell<dyn CommandListener>>>, mut level: i32) { Self::init(self, abeClientInformation, commandListener, level) }
}


