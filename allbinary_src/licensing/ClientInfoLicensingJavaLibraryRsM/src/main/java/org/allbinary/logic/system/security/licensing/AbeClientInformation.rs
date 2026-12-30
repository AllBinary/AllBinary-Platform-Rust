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
// package org.allbinary.logic.system.security.licensing
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::business::init::LicenseInitInfo::LicenseInitInfo;
use crate::org::allbinary::business::init::LicenseInitInfoUtil::LicenseInitInfoUtil;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::communication::log::PreLogUtil::PreLogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringValidationUtil::StringValidationUtil;
use crate::org::allbinary::logic::system::os::OperatingSystemFactory::OperatingSystemFactory;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;
use super::ClientInformation::ClientInformation;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

// This is the information sent to the license server
pub struct AbeClientInformation {
    pub base: ClientInformation,
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of AbeClientInformation
impl crate::java::lang::JavaCycles::JavaTrace for AbeClientInformation {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
    }
}


impl AbeClientInformation {
    

    pub fn new_struct(mut name: String, mut version: String, mut specialName: String, mut shortName: String) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(name, version, specialName, shortName);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut name: String, mut version: String, mut specialName: String, mut shortName: String) {
        let this: &mut Self = self;
    this.base.init_struct(name.clone(), version.clone(), specialName.clone(), shortName.clone());
        this.logUtil = LogUtil::getInstance();
        // super(...) is in the struct literal above
    }

    pub fn new(mut name: String, mut version: String, mut specialName: String, mut shortName: String) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(name, version, specialName, shortName);
        this
    }
    

    pub fn init(&mut self) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            { let java_arguments = ({ let java_argument = jcall!(OperatingSystemFactory::getInstance()).getOperatingSystemInstance(); java_argument },); crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn::setOperatingSystemInterface(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::logic::system::security::licensing::AbeClientInformation::AbeClientInformationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
            let mut licenseInitInfo: Option<Rc<RefCell<LicenseInitInfo>>> = jcall!(LicenseInitInfoUtil::getInstance()).read();
            { let java_arguments = ({ let java_argument = jcall!(licenseInitInfo).getLicenseId(); java_argument },); crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn::setLicenseId(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::logic::system::security::licensing::AbeClientInformation::AbeClientInformationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
            { let java_arguments = ({ let java_argument = jcall!(licenseInitInfo).getServerList(); java_argument },); crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn::setLicenseServers(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::logic::system::security::licensing::AbeClientInformation::AbeClientInformationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
            let mut stringValidationUtil: Option<Rc<RefCell<StringValidationUtil>>> = StringValidationUtil::getInstance();
            if { let java_receiver = stringValidationUtil.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); <dyn crate::org::allbinary::logic::system::security::licensing::AbeClientInformation::AbeClientInformationDyn>::getLicenseId(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::logic::system::security::licensing::AbeClientInformation::AbeClientInformationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); let java_result = jcall!(java_receiver).isEmpty(java_arguments.0); java_result } {
                let mut NONE: String = String::from("No License Id");
                { let java_arguments = (NONE.clone(),); crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn::setLicenseId(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::logic::system::security::licensing::AbeClientInformation::AbeClientInformationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
            }
            let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
            PreLogUtil::put({ let java_argument = jcall!(StringMaker::new()).append(String::from("Special Name: ")).append({ let java_argument = { let java_arguments = (); <dyn crate::org::allbinary::logic::system::security::licensing::AbeClientInformation::AbeClientInformationDyn>::getSpecialName(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::logic::system::security::licensing::AbeClientInformation::AbeClientInformationDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).CONSTRUCTOR.clone(); java_field }).clone());
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
            let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
            jcall!(logUtil).put(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).CONSTRUCTOR.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::system::security::licensing::AbeClientInformationInterface::AbeClientInformationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::AbeClientInformationInterface::AbeClientInformationInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " AbeClientInformation ClientInformation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::system::security::licensing::AbeClientInformation::AbeClientInformationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::AbeClientInformation::AbeClientInformationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " AbeClientInformation ClientInformation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: ClientInformation::default_struct(),
            logUtil: None,
        }
    }
}
impl std::ops::Deref for AbeClientInformation {
    type Target = ClientInformation;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for AbeClientInformation {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait AbeClientInformationDyn: crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn {
    fn as_AbeClientInformation(&self) -> &AbeClientInformation;
    fn as_AbeClientInformation_mut(&mut self) -> &mut AbeClientInformation;
}
impl AbeClientInformationDyn for AbeClientInformation {
    fn as_AbeClientInformation(&self) -> &AbeClientInformation { self }
    fn as_AbeClientInformation_mut(&mut self) -> &mut AbeClientInformation { self }
}

impl crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn for AbeClientInformation {
    fn as_ClientInformation(&self) -> &crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformation { &self.base }
    fn as_ClientInformation_mut(&mut self) -> &mut crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformation { &mut self.base }
}
impl crate::org::allbinary::logic::system::security::licensing::AbeClientInformationInterface::AbeClientInformationInterface for AbeClientInformation {
    fn init(&mut self) { Self::init(self) }
    fn getOperatingSystemInterface(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystemDyn>>> { crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformation::getOperatingSystemInterface(crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn::as_ClientInformation_mut(self)) }
    fn getName(&mut self) -> String { crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformation::getName(crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn::as_ClientInformation_mut(self)) }
    fn getSpecialName(&mut self) -> String { crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformation::getSpecialName(crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn::as_ClientInformation_mut(self)) }
    fn getVersion(&mut self) -> String { crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformation::getVersion(crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn::as_ClientInformation_mut(self)) }
    fn getLicenseId(&mut self) -> String { crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformation::getLicenseId(crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn::as_ClientInformation_mut(self)) }
    fn getLicenseServers(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> { crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformation::getLicenseServers(crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn::as_ClientInformation_mut(self)) }
    fn getLicenseServer(&mut self, p1: i32) -> String { crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformation::getLicenseServer(crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn::as_ClientInformation_mut(self), p1) }
    fn getNumberOfLicenseServers(&mut self) -> i32 { crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformation::getNumberOfLicenseServers(crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn::as_ClientInformation_mut(self)) }
    fn toHashtable(&mut self) -> Option<Rc<RefCell<crate::org::allbinary::util::ABHashtable::ABHashtable<crate::JavaObject, crate::JavaObject>>>> { crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformation::toHashtable(crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn::as_ClientInformation_mut(self)) }
    fn isSameId(&mut self, p1: String) -> bool { crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformation::isSameId(crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn::as_ClientInformation_mut(self), p1) }
    fn isLargerOrDifferentServerList(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) -> bool { crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformation::isLargerOrDifferentServerList(crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn::as_ClientInformation_mut(self), p1) }
    fn isHardSale(&mut self) -> bool { crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformation::isHardSale(crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn::as_ClientInformation_mut(self)) }
    fn toShortString(&mut self) -> String { crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformation::toShortString(crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn::as_ClientInformation_mut(self)) }
}


