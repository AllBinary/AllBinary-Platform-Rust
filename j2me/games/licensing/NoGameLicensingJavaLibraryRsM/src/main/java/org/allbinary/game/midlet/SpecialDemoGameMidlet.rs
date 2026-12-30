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
// package org.allbinary.game.midlet
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::system::security::licensing::ClientInformationFactory::ClientInformationFactory;
use crate::org::allbinary::logic::system::security::licensing::LicenseServerInitFileUtil::LicenseServerInitFileUtil;
use super::DemoGameMidlet::DemoGameMidlet;
use super::LicenseLoadingType::LicenseLoadingType;
use super::LicensedDemoSetupFactory::LicensedDemoSetupFactory;
use super::LicenseCheckRunnableFactory::LicenseCheckRunnableFactory;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct SpecialDemoGameMidlet {
    pub base: DemoGameMidlet,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of SpecialDemoGameMidlet
impl crate::java::lang::JavaCycles::JavaTrace for SpecialDemoGameMidlet {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}


impl SpecialDemoGameMidlet {
    

    pub fn new_struct(mut clientInformationFactory: Option<Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformationFactory::ClientInformationFactoryDyn>>>, mut licenseLoadingType: Option<Rc<RefCell<LicenseLoadingType>>>, mut demoSetupFactory: Option<Rc<RefCell<LicensedDemoSetupFactory>>>, mut licenseCheckRunnableFactory: Option<Rc<RefCell<LicenseCheckRunnableFactory>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(clientInformationFactory, licenseLoadingType, demoSetupFactory, licenseCheckRunnableFactory);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut clientInformationFactory: Option<Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformationFactory::ClientInformationFactoryDyn>>>, mut licenseLoadingType: Option<Rc<RefCell<LicenseLoadingType>>>, mut demoSetupFactory: Option<Rc<RefCell<LicensedDemoSetupFactory>>>, mut licenseCheckRunnableFactory: Option<Rc<RefCell<LicenseCheckRunnableFactory>>>) {
        let this: &mut Self = self;
    this.base.init_struct(clientInformationFactory.clone());
        // super(...) is in the struct literal above
    }

    pub fn new(mut clientInformationFactory: Option<Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformationFactory::ClientInformationFactoryDyn>>>, mut licenseLoadingType: Option<Rc<RefCell<LicenseLoadingType>>>, mut demoSetupFactory: Option<Rc<RefCell<LicensedDemoSetupFactory>>>, mut licenseCheckRunnableFactory: Option<Rc<RefCell<LicenseCheckRunnableFactory>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(clientInformationFactory, licenseLoadingType, demoSetupFactory, licenseCheckRunnableFactory);
        this
    }
    

    pub fn initView(&mut self) {
    }
    

    pub fn preInit(&mut self) {
        jcall!(LicenseServerInitFileUtil::new()).init();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::CommandListener::CommandListener>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::CommandListener::CommandListener>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " SpecialDemoGameMidlet DemoGameMidlet GameMidlet ProgressMidlet AllBinaryMidlet MIDlet ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::midlet::SpecialDemoGameMidlet::SpecialDemoGameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::midlet::SpecialDemoGameMidlet::SpecialDemoGameMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::midlet::ProgressMidlet::ProgressMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::midlet::ProgressMidlet::ProgressMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " SpecialDemoGameMidlet DemoGameMidlet GameMidlet ProgressMidlet AllBinaryMidlet MIDlet ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::midlet::ProgressMidlet::ProgressMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::midlet::ProgressMidlet::ProgressMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " SpecialDemoGameMidlet DemoGameMidlet GameMidlet ProgressMidlet AllBinaryMidlet MIDlet ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::midlet::ProgressMidlet::ProgressMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::midlet::ProgressMidlet::ProgressMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " SpecialDemoGameMidlet DemoGameMidlet GameMidlet ProgressMidlet AllBinaryMidlet MIDlet ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::midlet::ProgressMidlet::ProgressMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::midlet::ProgressMidlet::ProgressMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " SpecialDemoGameMidlet DemoGameMidlet GameMidlet ProgressMidlet AllBinaryMidlet MIDlet ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " SpecialDemoGameMidlet DemoGameMidlet GameMidlet ProgressMidlet AllBinaryMidlet MIDlet ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: DemoGameMidlet::default_struct(),
        }
    }
}
impl std::ops::Deref for SpecialDemoGameMidlet {
    type Target = DemoGameMidlet;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for SpecialDemoGameMidlet {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait SpecialDemoGameMidletDyn: crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidletDyn {
    fn as_SpecialDemoGameMidlet(&self) -> &SpecialDemoGameMidlet;
    fn as_SpecialDemoGameMidlet_mut(&mut self) -> &mut SpecialDemoGameMidlet;
    fn initView(&mut self) { SpecialDemoGameMidlet::initView(self.as_SpecialDemoGameMidlet_mut()) }
}
impl SpecialDemoGameMidletDyn for SpecialDemoGameMidlet {
    fn as_SpecialDemoGameMidlet(&self) -> &SpecialDemoGameMidlet { self }
    fn as_SpecialDemoGameMidlet_mut(&mut self) -> &mut SpecialDemoGameMidlet { self }
}

impl crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidletDyn for SpecialDemoGameMidlet {
    fn as_DemoGameMidlet(&self) -> &crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidlet { &self.base }
    fn as_DemoGameMidlet_mut(&mut self) -> &mut crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidlet { &mut self.base }
}
impl crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn for SpecialDemoGameMidlet {
    fn as_GameMidlet(&self) -> &crate::org::allbinary::game::midlet::GameMidlet::GameMidlet { &self.base.base }
    fn as_GameMidlet_mut(&mut self) -> &mut crate::org::allbinary::game::midlet::GameMidlet::GameMidlet { &mut self.base.base }
    fn setDemo(&mut self) { crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidlet::setDemo(crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidletDyn::as_DemoGameMidlet_mut(self)) }
    fn createGame(&mut self) { crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidlet::createGame(crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidletDyn::as_DemoGameMidlet_mut(self)) }
}
impl crate::javax::microedition::midlet::MIDlet::MIDletDyn for SpecialDemoGameMidlet {
    fn as_MIDlet(&self) -> &crate::javax::microedition::midlet::MIDlet::MIDlet { &self.base.base.base.base.base }
    fn as_MIDlet_mut(&mut self) -> &mut crate::javax::microedition::midlet::MIDlet::MIDlet { &mut self.base.base.base.base.base }
    fn startApp(&mut self) { crate::org::allbinary::game::midlet::GameMidlet::GameMidlet::startApp(crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::as_GameMidlet_mut(self)) }
    fn pauseApp(&mut self) { crate::org::allbinary::game::midlet::GameMidlet::GameMidlet::pauseApp(crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::as_GameMidlet_mut(self)) }
    fn destroyApp(&mut self, p1: bool) { crate::org::allbinary::game::midlet::GameMidlet::GameMidlet::destroyApp(crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::as_GameMidlet_mut(self), p1) }
    fn isResized(&mut self) -> bool { crate::org::allbinary::game::midlet::GameMidlet::GameMidlet::isResized(crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::as_GameMidlet_mut(self)) }
    fn setResized(&mut self, p1: bool) { crate::org::allbinary::game::midlet::GameMidlet::GameMidlet::setResized(crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::as_GameMidlet_mut(self), p1) }
}
impl crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn for SpecialDemoGameMidlet {
    fn as_AllBinaryMidlet(&self) -> &crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidlet { &self.base.base.base.base }
    fn as_AllBinaryMidlet_mut(&mut self) -> &mut crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidlet { &mut self.base.base.base.base }
    fn destroyAppInRunnable(&mut self, p1: bool, p2: bool) { crate::org::allbinary::game::midlet::GameMidlet::GameMidlet::destroyAppInRunnable(crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::as_GameMidlet_mut(self), p1, p2) }
    fn getCurrentStateHashtable(&mut self) -> Option<Rc<RefCell<crate::org::allbinary::util::ABHashtable::ABHashtable<crate::JavaObject, crate::JavaObject>>>> { crate::org::allbinary::game::midlet::GameMidlet::GameMidlet::getCurrentStateHashtable(crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::as_GameMidlet_mut(self)) }
}
impl crate::org::allbinary::midlet::ProgressMidlet::ProgressMidletDyn for SpecialDemoGameMidlet {
    fn as_ProgressMidlet(&self) -> &crate::org::allbinary::midlet::ProgressMidlet::ProgressMidlet { &self.base.base.base }
    fn as_ProgressMidlet_mut(&mut self) -> &mut crate::org::allbinary::midlet::ProgressMidlet::ProgressMidlet { &mut self.base.base.base }
    fn preInit(&mut self) { Self::preInit(self) }
}
impl crate::javax::microedition::lcdui::CommandListener::CommandListener for SpecialDemoGameMidlet {
    fn commandAction(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>, p2: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>>) { crate::org::allbinary::game::midlet::GameMidlet::GameMidlet::commandAction(crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::as_GameMidlet_mut(self), p1, p2) }
}


