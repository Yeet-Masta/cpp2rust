// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/cast_targets.h"

#include <llvm/ADT/STLExtras.h>

#include <functional>
#include <map>
#include <set>

namespace cpp2rust {
namespace {
// The objects that a complete object consists of: itself and its bases, where
// a virtual base is a single one. The path to each identifies it.
class Objects {
public:
  explicit Objects(const clang::CXXRecordDecl *decl)
      : decl_(decl->getDefinition()) {
    Add(decl_, {});
  }

  struct Object {
    const clang::CXXRecordDecl *record;
    BasePath path;
    std::vector<BasePath> public_bases;
  };

  const std::vector<Object> &all() const { return objects_; }

  // Whether the object at base is a public base of that at path, or the same.
  bool IsPublicBase(const BasePath &path, const BasePath &base) const {
    if (path == base) {
      return true;
    }
    return llvm::any_of(Get(path).public_bases, [&](const BasePath &next) {
      return IsPublicBase(next, base);
    });
  }

  BasePath GetPath(const BasePath &derived, const BasePath &rest) const {
    // The path starts again at a virtual base.
    BasePath path = derived;
    for (auto *field : rest) {
      if (GetBaseOfField(field)->isVirtual()) {
        path = {GetVirtualBase(field->getType()->getAsCXXRecordDecl())};
      } else {
        path.push_back(field);
      }
    }
    return path;
  }

private:
  const Object &Get(const BasePath &path) const {
    return objects_[indices_.at(path)];
  }

  clang::FieldDecl *GetVirtualBase(const clang::CXXRecordDecl *base) const {
    for (auto *field : GetVirtualBaseFields(decl_)) {
      if (field->getType()->getAsCXXRecordDecl()->getCanonicalDecl() ==
          base->getCanonicalDecl()) {
        return field;
      }
    }
    return nullptr;
  }

  void Add(const clang::CXXRecordDecl *record, const BasePath &path) {
    if (!indices_.emplace(path, objects_.size()).second) {
      return;
    }
    auto index = objects_.size();
    objects_.push_back({record, path, {}});
    for (const auto &base : record->bases()) {
      auto *type = base.getType()->getAsCXXRecordDecl()->getDefinition();
      if (!IsUserDefinedDecl(type)) {
        continue;
      }
      auto *field =
          base.isVirtual() ? GetVirtualBase(type) : GetBaseField(record, &base);
      if (!field) {
        continue;
      }
      auto to_base = base.isVirtual() ? BasePath() : path;
      to_base.push_back(field);
      if (base.getAccessSpecifier() == clang::AS_public) {
        objects_[index].public_bases.push_back(to_base);
      }
      Add(type, to_base);
    }
  }

  const clang::CXXRecordDecl *decl_;
  std::vector<Object> objects_;
  std::map<BasePath, size_t> indices_;
};
} // namespace

bool NamesCastSource(const clang::CXXRecordDecl *decl) {
  auto *record = decl->getDefinition();
  for (auto *field : GetVPtrPaths(record).front()) {
    auto *base = GetBaseOfField(field);
    if (base->isVirtual() || base->getAccessSpecifier() != clang::AS_public) {
      return true;
    }
  }
  return false;
}

std::vector<CastTarget> GetCastTargets(const clang::CXXRecordDecl *decl,
                                       const BasePath &vptr_path) {
  Objects objects(decl);
  std::vector<CastTarget> targets;
  auto add_targets = [&](const clang::CXXRecordDecl *source,
                         const BasePath &from) {
    auto *record = source ? source
                   : from.empty()
                       ? decl->getDefinition()
                       : from.back()->getType()->getAsCXXRecordDecl();
    std::set<const clang::CXXRecordDecl *> done;
    for (const auto &object : objects.all()) {
      // The other casts are resolved statically.
      if (record->getCanonicalDecl() == object.record->getCanonicalDecl() ||
          record->isDerivedFrom(object.record) ||
          !done.insert(object.record).second) {
        continue;
      }
      std::vector<const BasePath *> derived;
      std::vector<const BasePath *> all;
      for (const auto &other : objects.all()) {
        if (other.record != object.record) {
          continue;
        }
        all.push_back(&other.path);
        if (objects.IsPublicBase(other.path, from)) {
          derived.push_back(&other.path);
        }
      }
      if (derived.size() == 1) {
        targets.push_back({source, object.record, *derived.front()});
      } else if (all.size() == 1 && objects.IsPublicBase({}, from) &&
                 objects.IsPublicBase({}, *all.front())) {
        targets.push_back({source, object.record, *all.front()});
      }
    }
  };
  add_targets(nullptr, vptr_path);
  std::set<const clang::CXXRecordDecl *> sources;
  for (const auto &object : objects.all()) {
    if (UsesVTable(object.record) && NamesCastSource(object.record) &&
        objects.GetPath(object.path, GetVPtrPaths(object.record).front()) ==
            vptr_path &&
        sources.insert(object.record).second) {
      add_targets(object.record, object.path);
    }
  }
  return targets;
}
} // namespace cpp2rust
