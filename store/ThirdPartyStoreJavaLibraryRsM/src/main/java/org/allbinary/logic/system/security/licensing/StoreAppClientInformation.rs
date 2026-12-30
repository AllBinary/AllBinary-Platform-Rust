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
use crate::org::allbinary::thirdparty::store::LongArrayIdentifierInterface::LongArrayIdentifierInterface;
use super::AbeClientInformation::AbeClientInformation;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct StoreAppClientInformation {
    pub base: AbeClientInformation,
    pub longArrayIdentifier: Vec<i64>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of StoreAppClientInformation
impl crate::java::lang::JavaCycles::JavaTrace for StoreAppClientInformation {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

impl LongArrayIdentifierInterface for StoreAppClientInformation {
    fn getLongArrayIdentifier(&mut self) -> Vec<i64> { Self::getLongArrayIdentifier(self) }
}

impl StoreAppClientInformation {
    

    pub fn new_struct(mut name: String, mut version: String, mut specialName: String, mut shortName: String, mut longArrayIdentifier: Vec<i64>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(name, version, specialName, shortName, longArrayIdentifier);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut name: String, mut version: String, mut specialName: String, mut shortName: String, mut longArrayIdentifier: Vec<i64>) {
        let this: &mut Self = self;
    this.base.init_struct(name.clone(), version.clone(), specialName.clone(), shortName.clone());
        // super(...) is in the struct literal above
        this.longArrayIdentifier = longArrayIdentifier.clone();
    }

    pub fn new(mut name: String, mut version: String, mut specialName: String, mut shortName: String, mut longArrayIdentifier: Vec<i64>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(name, version, specialName, shortName, longArrayIdentifier);
        this
    }
    

    pub fn getLongArrayIdentifier(&mut self) -> Vec<i64> {
        return self.longArrayIdentifier.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn LongArrayIdentifierInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn LongArrayIdentifierInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::system::security::licensing::AbeClientInformationInterface::AbeClientInformationInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::AbeClientInformationInterface::AbeClientInformationInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " StoreAppClientInformation AbeClientInformation ClientInformation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::system::security::licensing::StoreAppClientInformation::StoreAppClientInformationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::StoreAppClientInformation::StoreAppClientInformationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::system::security::licensing::AbeClientInformation::AbeClientInformationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::AbeClientInformation::AbeClientInformationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " StoreAppClientInformation AbeClientInformation ClientInformation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::system::security::licensing::AbeClientInformation::AbeClientInformationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::AbeClientInformation::AbeClientInformationDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " StoreAppClientInformation AbeClientInformation ClientInformation ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: AbeClientInformation::default_struct(),
            longArrayIdentifier: Vec::new(),
        }
    }
}
impl std::ops::Deref for StoreAppClientInformation {
    type Target = AbeClientInformation;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for StoreAppClientInformation {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait StoreAppClientInformationDyn: crate::org::allbinary::logic::system::security::licensing::AbeClientInformation::AbeClientInformationDyn + crate::org::allbinary::thirdparty::store::LongArrayIdentifierInterface::LongArrayIdentifierInterface {
    fn as_StoreAppClientInformation(&self) -> &StoreAppClientInformation;
    fn as_StoreAppClientInformation_mut(&mut self) -> &mut StoreAppClientInformation;
}
impl StoreAppClientInformationDyn for StoreAppClientInformation {
    fn as_StoreAppClientInformation(&self) -> &StoreAppClientInformation { self }
    fn as_StoreAppClientInformation_mut(&mut self) -> &mut StoreAppClientInformation { self }
}

impl crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformationDyn for StoreAppClientInformation {
    fn as_ClientInformation(&self) -> &crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformation { &self.base.base }
    fn as_ClientInformation_mut(&mut self) -> &mut crate::org::allbinary::logic::system::security::licensing::ClientInformation::ClientInformation { &mut self.base.base }
}
impl crate::org::allbinary::logic::system::security::licensing::AbeClientInformation::AbeClientInformationDyn for StoreAppClientInformation {
    fn as_AbeClientInformation(&self) -> &crate::org::allbinary::logic::system::security::licensing::AbeClientInformation::AbeClientInformation { &self.base }
    fn as_AbeClientInformation_mut(&mut self) -> &mut crate::org::allbinary::logic::system::security::licensing::AbeClientInformation::AbeClientInformation { &mut self.base }
}
impl crate::org::allbinary::logic::system::security::licensing::AbeClientInformationInterface::AbeClientInformationInterface for StoreAppClientInformation {
    fn init(&mut self) { crate::org::allbinary::logic::system::security::licensing::AbeClientInformation::AbeClientInformation::init(crate::org::allbinary::logic::system::security::licensing::AbeClientInformation::AbeClientInformationDyn::as_AbeClientInformation_mut(self)) }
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


